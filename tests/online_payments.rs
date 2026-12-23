//! W13.1 and W13.2: paying online at the company's own provider. Only the provider's answer counts as money.

use app::actions::{self, data_exports};
use app::gateways::{self, Answer, Keys, Trouble};
use app::jobs::FollowOnlinePayments;
use app::mail::StaffAlert;
use app::models::{
    AuditAction, AuditLog, Booking, Company, Departure, DepartureStatus, Guest, OnlinePayment, OnlinePaymentStatus,
    Payment, PaymentAccount, PaymentStatus, Provider, SeatState, User,
};
use app::tenancy::{self, Tenant};
use app::testing::red_carabao;
use laravel::http::client::{self, Request};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};
use laravel::{db, mail};
use serde_json::Value;

const ONLINE: &str = "/settings/payments/online";

/// Every test starts on 1 January 2027 at 9:00 in the Philippines. Ana holds the only seat of a trip on 1 February until
/// the evening. She owes ₱2,500, and 30% of it secures her seat.
struct Trip {
    company: Company,
    departure: Departure,
    booking: Booking,
    ana: Guest,
    admin: User,
}

async fn trip(app: &Application) -> laravel::Result<Trip> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "office@example.com"
    })
    .await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
        capacity: 1,
        min_pax: 1,
    })
    .await?;
    let booking =
        create!(Booking::factory() { departure: &departure, downpayment_percent: 30, balance_due_days: 7 }).await?;
    let ana = create!(Guest::factory().lead() {
        booking: &booking,
        first_name: "Ana",
        last_name: "Cruz",
        email: "ana@example.com",
        held_until: "2027-01-01T10:00:00Z".parse::<Timestamp>()?,
    })
    .await?;

    Ok(Trip {
        company,
        departure,
        booking,
        ana,
        admin: User::factory().admin().create().await?,
    })
}

impl Trip {
    async fn link(&self) -> laravel::Result<String> {
        let link = tenancy::within(Tenant::Company(self.company.id), async || {
            let booking = Booking::query()
                .with((Booking::guests, Booking::payments, Booking::departure))
                .find_or_fail(self.booking.id)
                .await?;

            actions::payments::link(&booking).await
        })
        .await?;

        Ok(link.expect("something is left to pay"))
    }

    /// Press the button on the guest's page.
    async fn pay(&self, app: &Application, pays_all: bool) -> laravel::Result<TestResponse> {
        let action = action(app, self.link().await?).await;

        Ok(app
            .post(action)
            .json(json!({ "pays_all": pays_all }))
            .header("x-inertia", "true")
            .await)
    }

    async fn state(&self) -> laravel::Result<SeatState> {
        let mut booking = Booking::find_or_fail(self.booking.id).await?;
        booking.load(Booking::guests).await?;

        Ok(booking.state())
    }

    async fn connect(&self, app: &Application, form: Value) -> TestResponse {
        app.post(ONLINE).json(form).acting_as(&self.admin).await
    }
}

/// Where the button on the guest's page leads.
async fn action(app: &Application, link: String) -> String {
    let page = app.get(link).await;
    let page = page.assert_inertia();

    page.prop("online.action")
        .and_then(Value::as_str)
        .expect("paying online is possible")
        .to_owned()
}

fn address(response: &TestResponse) -> String {
    response.header("x-inertia-location").expect("another site").to_owned()
}

async fn last_page() -> laravel::Result<OnlinePayment> {
    OnlinePayment::query()
        .order_by(OnlinePayment::id.desc())
        .first_or_fail()
        .await
}

async fn return_link(trip: &Trip) -> laravel::Result<String> {
    let page = last_page().await?;

    tenancy::within(Tenant::Company(trip.company.id), async || {
        laravel::url::signed_route(
            app::http::handlers::public::my_online_payments::show,
            (trip.company.slug.clone(), trip.booking.id, page.reference.as_str()),
        )
    })
    .await
}

fn paymongo() -> Value {
    json!({ "provider": "paymongo", "is_test": false, "secret_key": "sk_live_secret_9876", "methods": ["card", "gcash"] })
}

/// What PayMongo says about a page, as in its documentation.
fn session(payments: Value) -> Value {
    json!({ "data": { "id": "cs_1", "attributes": {
        "checkout_url": "https://checkout.paymongo.com/cs_1",
        "status": "active",
        "payments": payments,
    } } })
}

fn paid(centavos: i64) -> Value {
    session(json!([
        { "id": "pay_0", "attributes": { "status": "failed", "amount": centavos, "currency": "PHP" } },
        { "id": "pay_1", "attributes": { "status": "paid", "amount": centavos, "currency": "PHP" } },
    ]))
}

#[laravel::test]
async fn a_guest_pays_online_and_has_their_seat_at_once(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.connect(&app, json!({ "provider": "practice" }))
        .await
        .assert_redirect_to("/settings/payments");

    let page = address(&trip.pay(&app, false).await?);
    app.get(&page)
        .await
        .assert_inertia()
        .component("public/PracticePayment")
        .equals("amount_centavos", 75_000);

    // Coming back proves nothing...
    let back = app
        .post(&page)
        .json(json!({ "pays": false }))
        .header("x-inertia", "true")
        .await;
    let back = address(&back);
    app.get(back.split('?').next().unwrap()).await.assert_forbidden();
    app.get(&back).await.assert_redirect();
    assert_eq!(Payment::query().count().await?, 0);
    assert_eq!(trip.state().await?, SeatState::Held);

    app.post(&page).json(json!({ "pays": true })).await;

    // They can come back as often as they like...
    for _ in 0..3 {
        app.get(&back).await.assert_redirect();
    }

    let payment = Payment::query().sole().await?;
    assert_eq!(
        (payment.amount_centavos, payment.status),
        (75_000, PaymentStatus::Accepted)
    );
    assert_eq!(
        (payment.way.as_str(), payment.checked_by.as_deref()),
        ("Practice (online)", Some("Practice"))
    );
    assert_eq!(trip.state().await?, SeatState::Confirmed);
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::PaymentReceived))
        .sole()
        .await?;
    assert_eq!(entry.actor_id, None);

    // The rest, whenever they want...
    let page = address(&trip.pay(&app, true).await?);
    app.post(&page).json(json!({ "pays": true })).await;
    app.job(FollowOnlinePayments).await.assert_succeeded();
    let all: Vec<i64> = Payment::query()
        .order_by(Payment::id.asc())
        .get()
        .await?
        .iter()
        .map(|payment| payment.amount_centavos)
        .collect();
    assert_eq!(all, [75_000, 175_000]);

    // Money goes back the way it came...
    app.post(format!("/bookings/{}/refunds", trip.booking.id))
        .json(json!({ "way": "Practice (online)", "amount_centavos": 10_000, "paid_on": "2027-01-01" }))
        .acting_as(&trip.admin)
        .await
        .assert_valid(&[]);

    Ok(())
}

#[laravel::test]
async fn a_wrong_key_is_never_saved_and_a_right_one_never_shown(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;

    for (change, field) in [
        (json!({ "secret_key": "" }), "secret_key"),
        (json!({ "secret_key": "sk_test_1" }), "secret_key"),
        (json!({ "methods": [] }), "methods"),
        (json!({ "methods": ["cash"] }), "methods"),
        (json!({ "provider": "maya" }), "public_key"),
    ] {
        let mut form = paymongo();
        form.as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        trip.connect(&app, form).await.assert_invalid(&[field]);
    }

    {
        let _http = client::fake().with("api.paymongo.com/*", client::response().status(401).json(json!({})));
        trip.connect(&app, paymongo()).await.assert_invalid(&["status"]);
    }

    {
        let refusal = json!({ "errors": [{ "code": "x", "detail": "gcash is not enabled." }] });
        let _http = client::fake().with("api.paymongo.com/*", client::response().status(400).json(refusal));
        trip.connect(&app, paymongo()).await.assert_invalid(&["status"]);
    }

    assert_eq!(PaymentAccount::query().count().await?, 0);

    // The page to prove it is closed again...
    let http = client::fake().with("api.paymongo.com/*", session(json!([])));
    trip.connect(&app, paymongo())
        .await
        .assert_redirect_to("/settings/payments");
    http.assert_sent(|request| request.url().ends_with("/checkout_sessions/cs_1/expire"));
    http.assert_sent(|request| {
        let sent = &request.data()["data"]["attributes"];

        sent["line_items"][0]["amount"] == 10_000 && sent["payment_method_types"] == json!(["card", "gcash"])
    });

    let account = PaymentAccount::query().sole().await?;
    assert_eq!(account.key_ending, "9876");
    let page = app.get("/settings/payments").acting_as(&trip.admin).await;
    page.assert_inertia().equals("account.key_ending", "9876");
    let kept = db::transaction(async |tx| {
        tx.query("SELECT concat((SELECT json_agg(t) FROM payment_accounts t), (SELECT json_agg(t) FROM audit_logs t)) AS text")
            .select()
            .await
    })
    .await?;
    let export = tenancy::within(Tenant::Company(trip.company.id), data_exports::zip).await?;

    for text in [
        page.text(),
        kept[0].try_get::<String>("text")?,
        String::from_utf8_lossy(&export).into_owned(),
    ] {
        assert!(!text.contains("sk_live_secret"));
    }

    // A wrong key later never takes the place of the one that works...
    drop(http);
    let _http = client::fake().with("api.paymongo.com/*", client::failed_connection());
    trip.connect(&app, paymongo()).await.assert_invalid(&["status"]);
    assert!(PaymentAccount::find_or_fail(account.id).await?.retired_at.is_none());

    Ok(())
}

#[laravel::test]
async fn test_money_never_reaches_a_guest(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mut keys = paymongo();
    keys["is_test"] = json!(true);
    keys["secret_key"] = json!("sk_test_1234");
    let http = client::fake().with("api.paymongo.com/*", session(json!([])));
    trip.connect(&app, keys).await.assert_redirect();
    assert!(!tenancy::within(Tenant::Company(trip.company.id), actions::payments::takes).await?);

    let start = async || {
        app.post(format!("{ONLINE}/tries"))
            .header("x-inertia", "true")
            .acting_as(&trip.admin)
            .await
    };
    assert_eq!(address(&start().await), "https://checkout.paymongo.com/cs_1");
    let back = format!("{ONLINE}/tries/{}", last_page().await?.reference);
    app.get(&back)
        .acting_as(&trip.admin)
        .await
        .assert_redirect_to("/settings/payments");
    assert!(PaymentAccount::query().sole().await?.tried_at.is_none());
    drop(http);

    let http = client::fake().with("api.paymongo.com/*", paid(10_000));
    app.get(&back)
        .acting_as(&trip.admin)
        .await
        .assert_redirect_to("/settings/payments");
    assert!(PaymentAccount::query().sole().await?.tried_at.is_some());
    assert_eq!(Payment::query().count().await?, 0);
    drop(http);

    // Live keys take real money, so nobody tries them...
    let _http = client::fake().with("api.paymongo.com/*", session(json!([])));
    trip.connect(&app, paymongo()).await.assert_redirect();
    start().await.assert_invalid(&["status"]);
    app.delete(ONLINE).acting_as(&trip.admin).await.assert_redirect();
    start().await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn pressing_twice_opens_one_page_and_another_amount_closes_it(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let account = PaymentAccount::factory().create().await?;
    let http = client::fake().with("api.paymongo.com/*", session(json!([])));
    let link = trip.link().await?;
    app.get(&link)
        .await
        .assert_inertia()
        .equals("online.provider", "PayMongo")
        .equals("online.methods", json!(["Card", "GCash"]));

    for _ in 0..2 {
        assert_eq!(
            address(&trip.pay(&app, false).await?),
            "https://checkout.paymongo.com/cs_1"
        );
    }

    assert_eq!(OnlinePayment::query().count().await?, 1);
    http.assert_sent(|request| {
        let sent = &request.data()["data"]["attributes"];

        sent["line_items"][0]["amount"] == 75_000 && !sent.to_string().contains("Cruz")
    });

    trip.pay(&app, true).await?;
    let pages = OnlinePayment::query().order_by(OnlinePayment::id.asc()).get().await?;
    assert_eq!(pages[0].status, OnlinePaymentStatus::Closed);
    assert_eq!(
        (pages[1].status, pages[1].amount_centavos),
        (OnlinePaymentStatus::Open, 250_000)
    );
    drop(http);

    // Whoever paid on the first page isn't asked again...
    let _http = client::fake().with("api.paymongo.com/*", paid(250_000));
    let answer = trip.pay(&app, true).await?;
    assert!(answer.header("x-inertia-location").is_none());
    assert_eq!(trip.state().await?, SeatState::Confirmed);
    assert_eq!(Payment::query().sole().await?.amount_centavos, 250_000);
    assert_eq!(account.id, pages[0].payment_account_id);

    Ok(())
}

#[laravel::test]
async fn paying_keeps_the_seat_a_little_longer_but_not_forever(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentAccount::factory().create().await?;
    let _http = client::fake().with("api.paymongo.com/*", session(json!([])));
    app.travel_to("2027-01-01T09:45:00Z".parse::<Timestamp>()?);
    trip.pay(&app, false).await?;
    let held =
        async || -> laravel::Result<Option<Timestamp>> { Ok(Guest::find_or_fail(trip.ana.id).await?.held_until) };
    assert_eq!(held().await?, Some("2027-01-01T10:45:00Z".parse()?));

    let booked = Booking::find_or_fail(trip.booking.id).await?.created_at;
    let mut ana = trip.ana.clone();
    update!(ana {
        held_until: booked + 47.hours() + 50.minutes()
    })
    .await?;
    app.travel_to(booked + 47.hours() + 40.minutes());
    trip.pay(&app, false).await?;
    assert_eq!(held().await?, Some(booked + 48.hours()));

    // Once the seat is free again, nobody pays for it by accident...
    app.travel_to(booked + 49.hours());
    app.get(trip.link().await?)
        .await
        .assert_inertia()
        .equals("online", json!(null));

    Ok(())
}

#[laravel::test]
async fn money_that_needs_a_person_reaches_the_office(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentAccount::factory().create().await?;
    let mail = mail::fake();
    let http = client::fake().with("api.paymongo.com/*", session(json!([])));
    trip.pay(&app, false).await?;
    drop(http);

    // Ana paid, but too late. Ben has the only seat...
    app.travel_to("2027-01-02T10:00:00Z".parse::<Timestamp>()?);
    let ben = create!(Booking::factory() { departure: &trip.departure }).await?;
    create!(Guest::factory().lead().confirmed() { booking: &ben }).await?;
    let _http = client::fake().with("api.paymongo.com/*", paid(75_000));
    app.job(FollowOnlinePayments).await.assert_succeeded();
    assert_eq!(Payment::query().sole().await?.amount_centavos, 75_000);
    assert_eq!(trip.state().await?, SeatState::Expired);
    mail.assert_queued_times::<StaffAlert>(1);
    app.job(FollowOnlinePayments).await.assert_succeeded();
    mail.assert_queued_times::<StaffAlert>(1);

    Ok(())
}

#[laravel::test]
async fn a_provider_that_fails_is_known_to_the_office_once(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentAccount::factory().create().await?;
    let mail = mail::fake();
    let http = client::fake().with("api.paymongo.com/*", client::response().status(503));

    for _ in 0..2 {
        trip.pay(&app, false).await?.assert_redirect();
    }

    mail.assert_queued_times::<StaffAlert>(1);
    app.get("/settings/payments")
        .acting_as(&trip.admin)
        .await
        .assert_inertia()
        .equals("account.problem", "PayMongo didn't answer. Try again in a few minutes.");
    drop(http);

    let _http = client::fake().with("api.paymongo.com/*", session(json!([])));
    trip.pay(&app, false).await?;
    assert_eq!(PaymentAccount::query().sole().await?.problem, None);

    // A silent provider later changes nothing about a page that is open...
    drop(_http);
    let _http = client::fake().with("api.paymongo.com/*", client::failed_connection());
    app.get(return_link(&trip).await?).await.assert_redirect();
    app.job(FollowOnlinePayments).await.assert_succeeded();
    assert_eq!(last_page().await?.status, OnlinePaymentStatus::Open);

    // After a week, someone has to look...
    app.travel(8.days());
    app.job(FollowOnlinePayments).await.assert_succeeded();
    assert_eq!(last_page().await?.status, OnlinePaymentStatus::Closed);
    mail.assert_queued_times::<StaffAlert>(2);

    Ok(())
}

#[laravel::test]
async fn keys_go_once_nothing_waits_for_them(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let account = PaymentAccount::factory().create().await?;
    let http = client::fake().with("api.paymongo.com/*", session(json!([])));
    trip.pay(&app, false).await?;
    let has_key =
        async || -> laravel::Result<bool> { Ok(PaymentAccount::find_or_fail(account.id).await?.secret_key.is_some()) };

    app.delete(ONLINE).acting_as(&trip.admin).await.assert_redirect();
    assert!(has_key().await?);
    app.job(FollowOnlinePayments).await.assert_succeeded();
    assert_eq!(last_page().await?.status, OnlinePaymentStatus::Open);

    app.travel(61.minutes());
    app.job(FollowOnlinePayments).await.assert_succeeded();
    http.assert_sent(|request| request.url().ends_with("/expire"));
    assert_eq!(last_page().await?.status, OnlinePaymentStatus::Closed);
    assert!(!has_key().await?);

    Ok(())
}

fn keys(provider: Provider, is_test: bool) -> Keys {
    Keys {
        provider,
        is_test,
        secret_key: "sk-secret".to_owned(),
        public_key: Some("pk-public".to_owned()),
        methods: vec!["card".to_owned()],
    }
}

#[laravel::test]
async fn maya_is_asked_the_way_it_wants(_app: Application) -> laravel::Result<()> {
    let page = gateways::NewPage {
        reference: "RC-1".to_owned(),
        title: "Kayangan Lake".to_owned(),
        amount_centavos: 75_050,
        return_url: "https://red-carabao.test/back".to_owned(),
    };
    let http = client::fake()
        .with(
            "pg-sandbox.paymaya.com/checkout/v1/checkouts",
            json!({ "checkoutId": "c1", "redirectUrl": "https://maya.test/c1" }),
        )
        .with(
            "pg.paymaya.com/payments/v1/payment-rrns/RC-1",
            client::sequence()
                .push(404)
                .push(json!([{ "id": "p0", "status": "PAYMENT_FAILED", "amount": "750.50", "currency": "PHP" }]))
                .push(json!([
                    { "id": "p0", "status": "PAYMENT_FAILED", "amount": "750.50", "currency": "PHP" },
                    { "id": "p1", "status": "PAYMENT_SUCCESS", "amount": "750.50", "currency": "PHP" },
                ]))
                .push(json!([{ "id": "p1", "status": "PAYMENT_SUCCESS", "amount": "750.50", "currency": "USD" }]))
                .push(json!("nothing we know")),
        );
    let opened = gateways::open(&keys(Provider::Maya, true), &page)
        .await
        .expect("a page");
    assert_eq!(
        (opened.provider_reference.as_str(), opened.url.as_str()),
        ("c1", "https://maya.test/c1")
    );
    http.assert_sent(|request: &Request| {
        request.data()["totalAmount"]["value"] == 750.5 && request.has_header("authorization", "Basic cGstcHVibGljOg==")
    });

    let live = keys(Provider::Maya, false);
    let ask = async || gateways::ask(&live, "RC-1", "c1").await;
    assert_eq!(ask().await.unwrap(), Answer::Open);
    assert_eq!(ask().await.unwrap(), Answer::Open);
    assert_eq!(
        ask().await.unwrap(),
        Answer::Paid {
            id: "p1".to_owned(),
            amount_centavos: 75_050
        }
    );
    // Other money is never counted as pesos...
    assert!(matches!(ask().await, Err(Trouble::Silent(_))));
    assert!(matches!(ask().await, Err(Trouble::Silent(_))));
    http.assert_sent(|request: &Request| request.has_header("authorization", "Basic c2stc2VjcmV0Og=="));
    assert!(!gateways::close(&live, "c1").await.unwrap());

    Ok(())
}

#[laravel::test]
async fn xendit_is_asked_the_way_it_wants(app: Application) -> laravel::Result<()> {
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let page = gateways::NewPage {
        reference: "RC-1".to_owned(),
        title: "Kayangan Lake".to_owned(),
        amount_centavos: 75_000,
        return_url: "https://red-carabao.test/back".to_owned(),
    };
    let payment = |status: &str| json!({ "status": status, "request_amount": 750, "currency": "PHP" });
    let http = client::fake()
        .with(
            "api.xendit.co/sessions/ps-1/cancel",
            client::sequence().push(json!({})).push(422),
        )
        .with(
            "api.xendit.co/sessions/ps-1",
            client::sequence()
                .push(json!({ "status": "ACTIVE" }))
                .push(json!({ "status": "EXPIRED" }))
                .push(json!({ "status": "COMPLETED", "payment_id": "py-1" }))
                .push(json!({ "status": "COMPLETED", "payment_id": "py-1" })),
        )
        .with(
            "api.xendit.co/sessions",
            json!({ "payment_session_id": "ps-1", "payment_link_url": "https://xen.test/1" }),
        )
        .with(
            "api.xendit.co/v3/payments/py-1",
            client::sequence().push(payment("PENDING")).push(payment("SUCCEEDED")),
        );
    let keys = keys(Provider::Xendit, false);
    let opened = gateways::open(&keys, &page).await.expect("a page");
    assert_eq!(
        (opened.provider_reference.as_str(), opened.url.as_str()),
        ("ps-1", "https://xen.test/1")
    );
    http.assert_sent(|request: &Request| {
        request.data()["amount"] == 750 && request.data()["expires_at"] == "2027-01-01T02:00:00Z"
    });

    for expected in [
        Answer::Open,
        Answer::Closed,
        Answer::Open,
        Answer::Paid {
            id: "py-1".to_owned(),
            amount_centavos: 75_000,
        },
    ] {
        assert_eq!(gateways::ask(&keys, "RC-1", "ps-1").await.unwrap(), expected);
    }

    assert!(gateways::close(&keys, "ps-1").await.unwrap());
    assert!(!gateways::close(&keys, "ps-1").await.unwrap());

    Ok(())
}

#[laravel::test]
async fn too_little_or_nothing_is_never_paid_online(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentAccount::factory().create().await?;
    let http = client::fake().with("api.paymongo.com/*", session(json!([])));
    create!(Payment::factory().accepted() { booking: &trip.booking, amount_centavos: 245_000 }).await?;
    trip.pay(&app, true).await?.assert_invalid(&["status"]);
    http.assert_nothing_sent();

    // The office can stop it while the guest reads the page...
    let action = action(&app, trip.link().await?).await;
    PaymentAccount::query().delete().await?;
    app.post(action).json(json!({})).await.assert_invalid(&["status"]);

    Ok(())
}
