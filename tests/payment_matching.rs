//! W13.8: comparing the online payments with the provider's records, and the disputes of guests.

use app::jobs::{FollowOnlinePayments, MatchAllPayments, MatchPayments};
use app::mail::{GuestMail, StaffAlert};
use app::models::{
    AuditAction, AuditLog, Booking, Company, Departure, DepartureStatus, DisputeStatus, GiftVoucher, GiftVoucherStatus,
    Guest, OnlinePayment, OnlinePaymentStatus, OnlineRefund, OnlineRefundStatus, Payment, PaymentAccount,
    PaymentDispute, PaymentKind, Provider, SeatState, User,
};
use app::testing::red_carabao;
use laravel::http::client::{self, HttpFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};
use laravel::{mail, queue};
use serde_json::Value;

/// It is 5 January 2027 at 9:00 in the Philippines. Ana paid ₱2,500 online on the 3rd for a trip in February.
struct Trip {
    company: Company,
    booking: Booking,
    account: PaymentAccount,
    page: OnlinePayment,
    manager: User,
}

async fn trip(app: &Application) -> laravel::Result<Trip> {
    trip_with(app, Provider::Paymongo).await
}

async fn trip_with(app: &Application, provider: Provider) -> laravel::Result<Trip> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "office@example.com"
    })
    .await?;
    app.travel_to("2027-01-03T01:00:00Z".parse::<Timestamp>()?);
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
    })
    .await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "Ana",
        last_name: "Cruz",
        email: "ana@example.com",
    })
    .await?;
    let account = create!(PaymentAccount::factory() { provider: provider }).await?;
    let page = create!(OnlinePayment::factory() {
        payment_account: &account,
        booking: &booking,
        reference: "TK-1",
        amount_centavos: 250_000,
        status: OnlinePaymentStatus::Paid,
        payment_number: "pay_1",
    })
    .await?;
    create!(Payment::factory().accepted() {
        booking: &booking,
        way: provider.way(),
        amount_centavos: 250_000,
        reference: "pay_1",
        payment_account_id: account.id,
    })
    .await?;
    app.travel_to("2027-01-05T01:00:00Z".parse::<Timestamp>()?);

    Ok(Trip {
        company,
        booking,
        account,
        page,
        manager: User::factory().create().await?,
    })
}

impl Trip {
    async fn compare(&self, app: &Application) {
        app.job(MatchPayments {
            company_id: self.company.id,
        })
        .await
        .assert_succeeded();
    }

    async fn page(&self, app: &Application) -> TestResponse {
        app.get("/payments/online").acting_as(&self.manager).await
    }

    async fn write_down(&self, app: &Application, amount_centavos: i64) -> TestResponse {
        app.post(format!("/online-payments/{}/refund", self.page.id))
            .json(json!({ "amount_centavos": amount_centavos }))
            .acting_as(&self.manager)
            .await
    }

    async fn leave(&self, app: &Application, reason: &str) -> TestResponse {
        app.post(format!("/online-payments/{}/exemption", self.page.id))
            .json(json!({ "reason": reason }))
            .acting_as(&self.manager)
            .await
    }

    async fn voucher(&self, status: GiftVoucherStatus) -> laravel::Result<(GiftVoucher, OnlinePayment)> {
        let voucher = create!(GiftVoucher::factory() { status: status, amount_centavos: 100_000 }).await?;
        let page = create!(OnlinePayment::factory() {
            payment_account: &self.account,
            gift_voucher_id: voucher.id,
            reference: "GV-1",
            provider_reference: "cs_v",
            amount_centavos: 100_000,
            status: OnlinePaymentStatus::Closed,
        })
        .await?;

        Ok((voucher, page))
    }
}

async fn payments(kind: PaymentKind) -> laravel::Result<Vec<Payment>> {
    Payment::query().filter(Payment::kind.eq(kind)).get().await
}

async fn seen(page: &OnlinePayment) -> laravel::Result<OnlinePayment> {
    OnlinePayment::find_or_fail(page.id).await
}

/// What PayMongo says about a page, as in its documentation.
fn session(payments: Value) -> Value {
    json!({ "data": { "id": "cs_1", "attributes": { "status": "expired", "payments": payments } } })
}

fn paid() -> Value {
    session(json!([
        { "id": "pay_0", "attributes": { "status": "failed", "amount": 250_000, "currency": "PHP" } },
        { "id": "pay_1", "attributes": { "status": "paid", "amount": 250_000, "currency": "PHP" } },
    ]))
}

/// Refunds of a payment. The first one always failed, so it counts for nothing.
fn refunds(centavos: &[i64]) -> Value {
    let mut refunds = vec![json!({ "id": "ref_0", "attributes": { "status": "failed", "amount": 5_000 } })];
    refunds.extend(centavos.iter().map(|amount| {
        // 4 January at 1:00 in the Philippines, which is still the 3rd in UTC...
        json!({ "id": "ref_1", "attributes": { "status": "succeeded", "amount": amount, "created_at": 1_798_995_600 } })
    }));

    json!({ "data": refunds })
}

fn paymongo(returned: &[i64]) -> HttpFake {
    client::fake()
        .with("api.paymongo.com/v1/checkout_sessions/*", paid())
        .with("api.paymongo.com/v1/refunds*", refunds(returned))
        .with("api.paymongo.com/v2/disputes*", no_disputes())
}

fn no_disputes() -> Value {
    json!({ "data": [], "has_more": false })
}

fn dispute(status: &str, payment: &str) -> Value {
    json!({ "data": [{
        "dispute_id": "dp_1",
        "status": status,
        "reason": "unrecognized_transaction",
        "dispute_amount": 250_000,
        "currency": "PHP",
        "disputed_at": "2027-01-04T02:00:00Z",
        "soonest_deadline": { "deadline_at": "2027-01-11T09:00:00Z" },
        "transaction_data": { "id": payment },
    }], "has_more": false })
}

fn disputed(answers: client::Sequence) -> HttpFake {
    client::fake()
        .with("api.paymongo.com/v1/checkout_sessions/*", paid())
        .with("api.paymongo.com/v1/refunds*", refunds(&[]))
        .with("api.paymongo.com/v2/disputes*", answers)
}

#[laravel::test]
async fn it_says_so_when_everything_matches(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let _http = paymongo(&[]);
    trip.page(&app)
        .await
        .assert_inertia()
        .component("payments/Online")
        .equals("accounts.0.matched_at", None::<String>);

    trip.compare(&app).await;

    let page = trip.page(&app).await;
    let page = page.assert_inertia();
    page.equals("differences", json!([]))
        .equals("disputes", json!([]))
        .equals("accounts.0.provider", "PayMongo")
        .equals("accounts.0.problem", None::<String>);
    assert!(page.prop("accounts.0.matched_at").is_some_and(Value::is_string));
    let page = seen(&trip.page).await?;
    assert_eq!((page.seen_centavos, page.returned_centavos), (Some(250_000), 0));

    Ok(())
}

#[laravel::test]
async fn money_that_only_the_provider_has_counts_once(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mut page = trip.page.clone();
    update!(page {
        status: OnlinePaymentStatus::Closed,
        payment_number: None::<String>,
    })
    .await?;
    Payment::query().delete().await?;
    let mut ana = Guest::query().first_or_fail().await?;
    update!(ana {
        confirmed_at: None::<Timestamp>,
        held_until: laravel::now().timestamp() + 1.hour(),
    })
    .await?;
    let mail = mail::fake();
    let _http = paymongo(&[]);

    trip.compare(&app).await;
    app.travel(25.hours());
    trip.compare(&app).await;

    let payments = payments(PaymentKind::Payment).await?;
    assert_eq!(payments.len(), 1);
    assert_eq!(
        (payments[0].amount_centavos, payments[0].reference.as_deref()),
        (250_000, Some("pay_1"))
    );
    let mut booking = Booking::find_or_fail(trip.booking.id).await?;
    booking.load(Booking::guests).await?;
    assert_eq!(booking.state(), SeatState::Confirmed);
    assert_eq!(seen(&page).await?.status, OnlinePaymentStatus::Paid);
    assert_eq!(mail.sent::<GuestMail>().len(), 1);
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    Ok(())
}

#[laravel::test]
async fn money_that_the_office_found_first_does_not_count_again(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mut page = trip.page.clone();
    update!(page {
        status: OnlinePaymentStatus::Closed
    })
    .await?;
    // Someone saw it in their account at PayMongo and wrote it down by hand...
    let mut payment = Payment::query().first_or_fail().await?;
    update!(payment {
        payment_account_id: None::<u64>,
        reference: None::<String>,
        created_at: laravel::now(),
    })
    .await?;
    let _http = paymongo(&[]);

    trip.compare(&app).await;

    assert_eq!(payments(PaymentKind::Payment).await?.len(), 1);
    assert_eq!(seen(&page).await?.status, OnlinePaymentStatus::Paid);

    Ok(())
}

#[laravel::test]
async fn money_that_came_and_went_changes_nothing(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mut page = trip.page.clone();
    update!(page {
        status: OnlinePaymentStatus::Closed
    })
    .await?;
    Payment::query().delete().await?;
    let _http = paymongo(&[250_000]);

    trip.compare(&app).await;

    assert!(payments(PaymentKind::Payment).await?.is_empty());
    assert_eq!(seen(&page).await?.status, OnlinePaymentStatus::Closed);
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    Ok(())
}

#[laravel::test]
async fn money_that_went_back_is_written_down_with_one_press(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mail = mail::fake();
    let _http = paymongo(&[60_000, 40_000]);
    trip.compare(&app).await;

    app.get("/portal")
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .equals("waiting.to_match", 1);
    app.get("/payments")
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .equals("to_match", 1)
        .equals("takes_online", true);
    app.get(format!("/bookings/{}", trip.booking.id))
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .equals("payments.is_off", true);
    trip.page(&app)
        .await
        .assert_inertia()
        .has("differences.0")
        .missing("differences.1")
        .equals("differences.0.difference.returned.amount_centavos", 100_000)
        .equals("differences.0.difference.returned.is_lost", false)
        .equals("differences.0.subject.name", "Ana Cruz")
        .equals("differences.0.number", "pay_1");

    // Only what the page showed, so nothing is written down that changed meanwhile...
    trip.write_down(&app, 90_000)
        .await
        .assert_invalid_messages(&[("status", "This changed meanwhile. Look at it again.")]);
    trip.write_down(&app, 100_000).await.assert_redirect();
    trip.write_down(&app, 100_000)
        .await
        .assert_invalid_messages(&[("status", "This changed meanwhile. Look at it again.")]);

    let refunds = payments(PaymentKind::Refund).await?;
    assert_eq!(refunds.len(), 1);
    assert_eq!(
        (refunds[0].amount_centavos, refunds[0].way.as_str(), refunds[0].paid_on),
        (100_000, "PayMongo (online)", date(2027, 1, 4))
    );
    assert_eq!(refunds[0].added_by.as_deref(), Some(trip.manager.name.as_str()));
    assert_eq!(mail.sent::<GuestMail>().len(), 1);
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));
    app.travel(25.hours());
    trip.compare(&app).await;
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_refund_that_we_asked_for_ourselves_is_no_difference(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let _http = paymongo(&[100_000]);
    let payment = Payment::query().first_or_fail().await?;
    let mut refund = create!(OnlineRefund::factory() {
        payment_account: &trip.account,
        booking: &trip.booking,
        payment: &payment,
        amount_centavos: 100_000,
        status: OnlineRefundStatus::Sent,
    })
    .await?;

    // The provider is done before we hear about it...
    trip.compare(&app).await;
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    // It failed for us, but the money left...
    update!(refund {
        status: OnlineRefundStatus::Failed
    })
    .await?;
    trip.page(&app)
        .await
        .assert_inertia()
        .has("differences.0")
        .missing("differences.1");

    Ok(())
}

#[laravel::test]
async fn a_difference_can_be_left_with_a_reason(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let _http = client::fake()
        .with("api.paymongo.com/v1/checkout_sessions/*", paid())
        .with(
            "api.paymongo.com/v1/refunds*",
            client::sequence()
                .push(refunds(&[100_000]))
                .push(refunds(&[100_000]))
                .push(refunds(&[100_000, 30_000])),
        )
        .with("api.paymongo.com/v2/disputes*", no_disputes());
    trip.compare(&app).await;

    trip.leave(&app, "").await.assert_invalid(&["reason"]);
    trip.leave(&app, "Written down already as cash").await.assert_redirect();
    trip.leave(&app, "Again")
        .await
        .assert_invalid_messages(&[("status", "This changed meanwhile. Look at it again.")]);

    assert!(payments(PaymentKind::Refund).await?.is_empty());
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::DifferenceLeft))
        .first_or_fail()
        .await?;
    assert_eq!(entry.after.expect("a reason")["reason"], "Written down already as cash");
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));
    app.travel(25.hours());
    trip.compare(&app).await;
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    // More went back since then...
    app.travel(25.hours());
    trip.compare(&app).await;
    trip.page(&app)
        .await
        .assert_inertia()
        .has("differences.0")
        .missing("differences.1")
        .equals("differences.0.difference.returned.amount_centavos", 30_000);

    Ok(())
}

#[laravel::test]
async fn a_payment_that_the_provider_does_not_have_stays_counted(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let _http = client::fake()
        .with("api.paymongo.com/v1/checkout_sessions/*", session(json!([])))
        .with("api.paymongo.com/v2/disputes*", no_disputes());

    trip.compare(&app).await;

    trip.page(&app)
        .await
        .assert_inertia()
        .has("differences.0")
        .missing("differences.1")
        .equals("differences.0.difference", "missing");
    assert_eq!(payments(PaymentKind::Payment).await?.len(), 1);
    trip.write_down(&app, 250_000).await.assert_invalid(&["status"]);
    trip.leave(&app, "PayMongo found it").await.assert_redirect();
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_provider_that_does_not_answer_changes_nothing(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let first = paymongo(&[100_000]);
    trip.compare(&app).await;
    drop(first);
    let before = seen(&trip.page).await?;
    app.travel(25.hours());

    let _http = client::fake().with("api.paymongo.com/*", client::failed_connection());
    trip.compare(&app).await;

    let after = seen(&trip.page).await?;
    assert_eq!(
        (after.seen_at, after.returned_centavos),
        (before.seen_at, before.returned_centavos)
    );
    let page = trip.page(&app).await;
    let page = page.assert_inertia();
    page.has("differences.0").missing("differences.1");
    assert!(page.prop("accounts.0.problem").is_some_and(Value::is_string));
    assert_eq!(payments(PaymentKind::Payment).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn one_payment_that_is_refused_never_stops_the_others(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let other = create!(OnlinePayment::factory() {
        payment_account: &trip.account,
        booking: &trip.booking,
        provider_reference: "cs_gone",
        status: OnlinePaymentStatus::Closed,
    })
    .await?;
    let gone = json!({ "errors": [{ "detail": "No such session." }] });
    let _http = client::fake()
        .with(
            "api.paymongo.com/v1/checkout_sessions/cs_gone",
            client::response().status(404).json(gone),
        )
        .with("api.paymongo.com/v1/checkout_sessions/cs_1", paid())
        .with("api.paymongo.com/v1/refunds*", refunds(&[]))
        .with("api.paymongo.com/v2/disputes*", no_disputes());

    trip.compare(&app).await;

    assert_eq!(seen(&trip.page).await?.seen_centavos, Some(250_000));
    let other = seen(&other).await?;
    assert!(other.seen_at.is_some());
    assert_eq!(other.seen_centavos, None);
    trip.page(&app)
        .await
        .assert_inertia()
        .equals("accounts.0.problem", None::<String>);

    Ok(())
}

#[laravel::test]
async fn a_key_that_stopped_working_is_said_once_for_all(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    OnlinePayment::factory()
        .for_(OnlinePayment::payment_account, &trip.account)
        .for_(OnlinePayment::booking, &trip.booking)
        .state(|page, _| page.status(OnlinePaymentStatus::Paid))
        .count(5)
        .create()
        .await?;
    let refusal = json!({ "errors": [{ "detail": "API key is invalid." }] });
    let http = client::fake().with("api.paymongo.com/*", client::response().status(401).json(refusal));

    trip.compare(&app).await;

    // Three payments and the disputes. The rest are asked about tomorrow...
    http.assert_sent_count(4);
    let page = trip.page(&app).await;
    let page = page.assert_inertia();
    let problem = page.prop("accounts.0.problem").and_then(Value::as_str);
    assert!(problem.is_some_and(|text| text == "PayMongo says: this key isn't right."));

    Ok(())
}

#[laravel::test]
async fn each_payment_is_asked_about_when_its_turn_comes(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let http = paymongo(&[]);
    // One of an Admin who tried the provider, and one that nobody paid...
    for (booking_id, status) in [
        (None, OnlinePaymentStatus::Paid),
        (Some(trip.booking.id), OnlinePaymentStatus::Open),
    ] {
        create!(OnlinePayment::factory() {
            payment_account: &trip.account,
            booking_id: booking_id,
            status: status,
        })
        .await?;
    }

    trip.compare(&app).await;
    http.assert_sent_count(3);
    // It has its answer for today...
    trip.compare(&app).await;
    http.assert_sent_count(4);
    app.travel(21.hours());
    trip.compare(&app).await;
    http.assert_sent_count(7);
    // After a week, only once a week...
    app.travel((24 * 7).hours());
    trip.compare(&app).await;
    http.assert_sent_count(10);
    app.travel(48.hours());
    trip.compare(&app).await;
    http.assert_sent_count(11);
    app.travel((24 * 90).hours());
    trip.compare(&app).await;
    http.assert_sent_count(12);

    Ok(())
}

#[laravel::test]
async fn a_manager_can_ask_at_any_time(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let http = paymongo(&[]);
    trip.compare(&app).await;
    http.assert_sent_count(3);
    app.travel(1.hour());
    let queue = queue::fake();

    let ask = || async {
        app.post("/payments/online")
            .json(json!({}))
            .acting_as(&trip.manager)
            .await
    };
    ask().await.assert_redirect();
    queue.assert_pushed_where::<MatchPayments>(|job| job.company_id == trip.company.id);
    trip.page(&app).await.assert_inertia().equals("is_running", true);
    ask()
        .await
        .assert_invalid_messages(&[("status", "We just checked. Try again in a few minutes.")]);
    queue.assert_pushed_times::<MatchPayments>(1);

    app.travel(1.minute());
    trip.compare(&app).await;
    http.assert_sent_count(6);
    trip.page(&app).await.assert_inertia().equals("is_running", false);

    Ok(())
}

#[laravel::test]
async fn only_companies_with_an_account_are_checked_each_day(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    Company::factory().create().await?;
    let queue = queue::fake();

    app.job(MatchAllPayments).await.assert_succeeded();

    queue.assert_pushed_times::<MatchPayments>(1);
    queue.assert_pushed_where::<MatchPayments>(|job| job.company_id == trip.company.id);

    // Its keys are gone, so there is nothing to ask with...
    let mut account = trip.account.clone();
    update!(account {
        retired_at: laravel::now()
    })
    .await?;
    app.job(FollowOnlinePayments).await.assert_succeeded();
    app.job(MatchAllPayments).await.assert_succeeded();
    queue.assert_pushed_times::<MatchPayments>(1);
    trip.page(&app).await.assert_inertia().equals("accounts", json!([]));
    app.post("/payments/online")
        .json(json!({}))
        .acting_as(&trip.manager)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn the_limit_for_refunds_counts_here_too(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mut company = trip.company.clone();
    update!(company {
        refund_limit_centavos: 50_000
    })
    .await?;
    let _http = paymongo(&[100_000]);
    trip.compare(&app).await;

    trip.write_down(&app, 100_000)
        .await
        .assert_invalid(&["amount_centavos"]);

    let admin = User::factory().admin().create().await?;
    app.post(format!("/online-payments/{}/refund", trip.page.id))
        .json(json!({ "amount_centavos": 100_000 }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(payments(PaymentKind::Refund).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_gift_voucher_is_compared_too(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let (voucher, page) = trip.voucher(GiftVoucherStatus::Unpaid).await?;
    let of_voucher = session(json!([
        { "id": "pay_v", "attributes": { "status": "paid", "amount": 100_000, "currency": "PHP" } },
    ]));
    let _http = client::fake()
        .with("api.paymongo.com/v1/checkout_sessions/cs_v", of_voucher)
        .with("api.paymongo.com/v1/checkout_sessions/cs_1", paid())
        .with(
            "api.paymongo.com/v1/refunds?data.attributes.payment_id=pay_v",
            client::sequence().push(refunds(&[])).push(refunds(&[100_000])),
        )
        .with("api.paymongo.com/v1/refunds*", refunds(&[]))
        .with("api.paymongo.com/v2/disputes*", no_disputes());

    trip.compare(&app).await;
    let voucher = GiftVoucher::find_or_fail(voucher.id).await?;
    assert_eq!(voucher.status, GiftVoucherStatus::Active);

    app.travel(25.hours());
    trip.compare(&app).await;
    trip.page(&app)
        .await
        .assert_inertia()
        .has("differences.0")
        .missing("differences.1")
        .equals("differences.0.subject.kind", "voucher")
        .equals("differences.0.subject.href", format!("/vouchers/{}", voucher.id));
    app.post(format!("/online-payments/{}/refund", page.id))
        .json(json!({ "amount_centavos": 100_000 }))
        .acting_as(&trip.manager)
        .await
        .assert_invalid(&["status"]);

    app.post(format!("/vouchers/{}/return", voucher.id))
        .json(json!({ "way": "PayMongo (online)", "returned_on": "2027-01-06" }))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_dispute_is_told_in_time(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mail = mail::fake();
    let _http = disputed(
        client::sequence()
            .push(dispute("needs_response", "pay_1"))
            .push(dispute("needs_response", "pay_1"))
            .push(dispute("needs_response", "pay_1"))
            .push(dispute("needs_response", "pay_1"))
            .push(dispute("under_review", "pay_1"))
            .push(dispute("won", "pay_1"))
            .push(dispute("won", "pay_1")),
    );
    let subjects = || {
        mail.queued::<StaffAlert>()
            .iter()
            .map(|alert| alert.mailable().subject.clone())
            .collect::<Vec<_>>()
    };

    trip.compare(&app).await;
    assert_eq!(subjects(), ["A guest disputes a card payment"]);
    trip.page(&app)
        .await
        .assert_inertia()
        .equals("differences", json!([]))
        .equals("disputes.0.status", "needs_answer")
        .equals("disputes.0.reason", "Unrecognized transaction")
        .equals("disputes.0.amount_centavos", 250_000)
        .equals("disputes.0.answer_by", "2027-01-11T09:00:00Z");
    app.get("/portal")
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .equals("waiting.to_match", 1);

    // 8 January at 9:00, three days and some hours before the last moment, and then a day later...
    app.travel(72.hours());
    trip.compare(&app).await;
    assert_eq!(subjects().len(), 1);
    app.travel(24.hours());
    trip.compare(&app).await;
    trip.compare(&app).await;
    assert_eq!(subjects()[1..], ["Answer a dispute now, or lose the money"]);

    app.travel(24.hours());
    trip.compare(&app).await;
    assert_eq!(subjects().len(), 2);
    app.travel(24.hours());
    trip.compare(&app).await;
    trip.compare(&app).await;
    assert_eq!(subjects()[2..], ["You won a dispute"]);
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_lost_dispute_is_written_down_without_an_email(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mail = mail::fake();
    let _http = disputed(client::sequence().push(dispute("lost", "pay_1")));

    trip.compare(&app).await;

    let subjects: Vec<String> = mail
        .queued::<StaffAlert>()
        .iter()
        .map(|alert| alert.mailable().subject.clone())
        .collect();
    assert_eq!(subjects, ["You lost a dispute"]);
    trip.page(&app)
        .await
        .assert_inertia()
        .equals("differences.0.difference.returned.amount_centavos", 250_000)
        .equals("differences.0.difference.returned.is_lost", true);
    trip.write_down(&app, 250_000).await.assert_redirect();

    let refunds = payments(PaymentKind::Refund).await?;
    assert_eq!((refunds.len(), refunds[0].paid_on), (1, date(2027, 1, 5)));
    assert_eq!(mail.sent::<GuestMail>().len() + mail.queued::<GuestMail>().len(), 0);
    trip.page(&app).await.assert_inertia().equals("differences", json!([]));

    Ok(())
}

#[laravel::test]
async fn disputes_of_other_payments_are_left_alone(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mail = mail::fake();
    let _http = disputed(client::sequence().push(dispute("needs_response", "pay_of_their_shop")));

    trip.compare(&app).await;

    assert_eq!(PaymentDispute::query().count().await?, 0);
    assert!(mail.queued::<StaffAlert>().is_empty());

    Ok(())
}

#[laravel::test]
async fn it_says_when_disputes_cannot_be_seen(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let refusal = json!({ "errors": [{ "detail": "This isn't on for your account." }] });
    let _http = disputed(
        client::sequence()
            .push(client::response().status(403).json(refusal))
            .push(client::failed_connection())
            .push(no_disputes()),
    );

    for has_problem in [true, true, false] {
        trip.compare(&app).await;
        let page = trip.page(&app).await;
        let page = page.assert_inertia();
        page.equals("accounts.0.problem", None::<String>)
            .equals("accounts.0.hides_disputes", has_problem);
    }

    Ok(())
}

#[laravel::test]
async fn a_dispute_has_a_page_with_the_facts(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mut booking = trip.booking.clone();
    update!(booking {
        terms_accepted_at: laravel::now(),
        booking_terms: "Bring a towel.",
    })
    .await?;
    let mut ana = Guest::query().first_or_fail().await?;
    update!(ana {
        arrived_at: laravel::now()
    })
    .await?;
    let dispute = create!(PaymentDispute::factory() {
        payment_account: &trip.account,
        online_payment: &trip.page,
    })
    .await?;
    let (voucher, page) = trip.voucher(GiftVoucherStatus::Active).await?;
    let of_voucher = create!(PaymentDispute::factory() {
        payment_account: &trip.account,
        online_payment: &page,
        status: DisputeStatus::Won,
    })
    .await?;
    let show = |id: u64| app.get(format!("/payments/disputes/{id}")).acting_as(&trip.manager);

    let page = show(dispute.id).await;
    let page = page.assert_inertia();
    page.component("payments/Dispute")
        .equals("dispute.number", "pay_1")
        .equals("booking.lead_guest", "Ana Cruz")
        .equals("booking.terms.booking_terms", "Bring a towel.")
        .equals("booking.payments.0.amount_centavos", 250_000)
        .equals("voucher", None::<String>);
    assert!(page.prop("booking.terms_accepted_at").is_some_and(Value::is_string));
    assert!(page.prop("booking.guests.0.arrived_at").is_some_and(Value::is_string));
    show(of_voucher.id)
        .await
        .assert_inertia()
        .equals("voucher.reference", voucher.reference.as_str())
        .equals("booking", None::<String>);

    Ok(())
}

#[laravel::test]
async fn maya_says_that_money_went_back_but_not_how_much(app: Application) -> laravel::Result<()> {
    let trip = trip_with(&app, Provider::Maya).await?;
    let payment = |status: &str| json!([{ "id": "pay_1", "status": status, "amount": "2500.00", "currency": "PHP" }]);
    let _http = client::fake().with(
        "pg.paymaya.com/payments/v1/payment-rrns/TK-1",
        client::sequence()
            .push(404)
            .push(payment("PAYMENT_FAILED"))
            .push(payment("PAYMENT_SUCCESS"))
            .push(payment("REFUNDED"))
            .push(payment("VOIDED")),
    );
    let mut counts = Vec::new();

    for _ in 0..4 {
        trip.compare(&app).await;
        counts.push(trip.page(&app).await.assert_inertia().prop("differences").cloned());
        app.travel(21.hours());
    }

    let kinds: Vec<Value> = counts
        .into_iter()
        .flatten()
        .map(|rows| rows[0]["difference"].clone())
        .collect();
    assert_eq!(
        kinds,
        [Value::Null, json!("missing"), Value::Null, json!("returned_some")]
    );
    trip.write_down(&app, 300_000)
        .await
        .assert_invalid_messages(&[("amount_centavos", "The guest paid ₱2,500.00.")]);
    trip.write_down(&app, 50_000).await.assert_redirect();
    trip.page(&app)
        .await
        .assert_inertia()
        .equals("differences", json!([]))
        .equals("accounts.0.tells_disputes", false);

    // A payment that was taken back whole has an amount...
    trip.compare(&app).await;
    trip.page(&app)
        .await
        .assert_inertia()
        .equals("differences.0.difference.returned.amount_centavos", 200_000);

    Ok(())
}

#[laravel::test]
async fn xendit_is_asked_the_way_it_wants(app: Application) -> laravel::Result<()> {
    let trip = trip_with(&app, Provider::Xendit).await?;
    let told = |id: &str, status: &str, payment: &str| {
        json!({
            "id": id,
            "status": status,
            "amount": { "initial": 2_500, "terminal": null },
            "currency": "PHP",
            "category": "SERVICES_NOT_PROVIDED",
            "payment_id": payment,
            "created_at": "2027-01-04T02:00:00Z",
            "due_date": "2027-01-11T09:00:00Z",
        })
    };
    let http = client::fake()
        .with(
            "api.xendit.co/sessions/cs_1",
            json!({ "status": "COMPLETED", "payment_id": "pay_1" }),
        )
        .with(
            "api.xendit.co/v3/payments/pay_1",
            json!({ "status": "SUCCEEDED", "request_amount": 2_500, "currency": "PHP" }),
        )
        .with(
            "api.xendit.co/v3/refunds*",
            json!([
                { "id": "rfd-0", "status": "FAILED", "amount": 10 },
                { "id": "rfd-1", "status": "SUCCEEDED", "amount": 500.5, "created": "2027-01-04T02:00:00Z" },
            ]),
        )
        .with(
            "api.xendit.co/v1/disputes*",
            client::sequence()
                .push(json!({
                    "data": [told("dsp-0", "ACTION_REQUIRED", "pay_x")],
                    "pagination": { "has_more": true, "next_cursor": "abc" },
                }))
                .push(json!({
                    "data": [told("dsp-1", "ACTION_REQUIRED", "pay_1")],
                    "pagination": { "has_more": false, "next_cursor": null },
                })),
        );

    trip.compare(&app).await;

    http.assert_sent(|request| request.url().contains("cursor=abc"));
    let page = seen(&trip.page).await?;
    assert_eq!(
        (page.seen_centavos, page.returned_centavos, page.returned_on),
        (Some(250_000), 50_050, Some(date(2027, 1, 4)))
    );
    let disputes = PaymentDispute::query().get().await?;
    assert_eq!(disputes.len(), 1);
    assert_eq!(
        (
            disputes[0].reference.as_str(),
            disputes[0].amount_centavos,
            disputes[0].reason.as_deref(),
            disputes[0].status
        ),
        (
            "dsp-1",
            250_000,
            Some("Services not provided"),
            DisputeStatus::NeedsAnswer
        )
    );

    Ok(())
}
