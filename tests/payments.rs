//! W13.4 and W13.6: what guests pay, who checks it and what it does to their seats.

use app::jobs::SendReminders;
use app::mail::GuestMail;
use app::models::{
    AuditAction, AuditLog, Booking, Company, Departure, DepartureStatus, Guest, GuestEmail, GuestEmailKind, Payment,
    PaymentKind, PaymentStatus, PaymentWay, Role, SeatState, User,
};
use app::testing::red_carabao;
use app::{actions, tenancy};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

/// Every test starts on 1 January 2027 at 9:00 in the Philippines. The trip leaves on 1 February with two seats, and Ana
/// holds one of them until the evening. She owes ₱2,500, and 30% of it secures her seat.
struct Trip {
    company: Company,
    departure: Departure,
    booking: Booking,
    marco: User,
}

async fn trip(app: &Application) -> laravel::Result<Trip> {
    let company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    create!(PaymentWay::factory() { name: "GCash" }).await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
        capacity: 2,
        min_pax: 1,
    })
    .await?;
    let booking =
        create!(Booking::factory() { departure: &departure, downpayment_percent: 30, balance_due_days: 7 }).await?;
    guest(&booking, "Ana").await?;

    Ok(Trip {
        company,
        departure,
        booking,
        marco: User::factory().create().await?,
    })
}

async fn guest(booking: &Booking, name: &str) -> laravel::Result<Guest> {
    create!(Guest::factory().lead() {
        booking: booking,
        first_name: name,
        last_name: "Cruz",
        email: format!("{}@example.com", name.to_lowercase()),
        held_until: "2027-01-01T10:00:00Z".parse::<Timestamp>()?,
    })
    .await
}

impl Trip {
    async fn link(&self) -> laravel::Result<Option<String>> {
        tenancy::within(tenancy::Tenant::Company(self.company.id), async || {
            let booking = Booking::query()
                .with((Booking::guests, Booking::payments, Booking::departure))
                .find_or_fail(self.booking.id)
                .await?;

            actions::payments::link(&booking).await
        })
        .await
    }

    async fn send(&self, app: &Application, changes: Value) -> laravel::Result<TestResponse> {
        let mut form = json!({
            "way": "GCash",
            "amount_centavos": 75_000,
            "paid_on": "2027-01-01",
            "reference": "1234 567 890123",
        });
        form.as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());

        Ok(app
            .post(self.link().await?.expect("something is left"))
            .json(form)
            .await)
    }

    async fn post(&self, app: &Application, path: &str, form: Value) -> TestResponse {
        app.post(path).json(form).acting_as(&self.marco).await
    }

    async fn record(&self, app: &Application, changes: Value) -> TestResponse {
        let mut form = json!({ "way": "Cash", "amount_centavos": 75_000, "paid_on": "2027-01-01" });
        form.as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());

        self.post(app, &format!("/bookings/{}/payments", self.booking.id), form)
            .await
    }

    async fn state(&self) -> laravel::Result<SeatState> {
        let mut booking = Booking::find_or_fail(self.booking.id).await?;
        booking.load(Booking::guests).await?;

        Ok(booking.state())
    }
}

async fn last_payment() -> laravel::Result<Payment> {
    Payment::query().order_by(Payment::id.desc()).first_or_fail().await
}

async fn last_email() -> laravel::Result<GuestEmail> {
    GuestEmail::query()
        .order_by(GuestEmail::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_guest_shows_that_they_paid_and_the_office_confirms_the_seats(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let link = trip.link().await?.unwrap();
    app.get(link.split('?').next().unwrap()).await.assert_forbidden();
    app.get(&link)
        .await
        .assert_inertia()
        .component("public/Pay")
        .equals("ways.0.account_number", "0917 555 0123")
        .equals("money.owed_centavos", 250_000)
        .equals("money.due_now_centavos", 75_000)
        .equals("money.due_on", "2027-01-25");

    trip.send(&app, json!({})).await?.assert_redirect_to(&link);
    let payment = last_payment().await?;
    assert_eq!((payment.status, payment.added_by), (PaymentStatus::Waiting, None));
    assert_eq!(trip.state().await?, SeatState::Held);
    app.get(&link)
        .await
        .assert_inertia()
        .equals("money.paid_centavos", 0)
        .equals("money.waiting_centavos", 75_000);

    // The seats stay held while the office looks for the money...
    app.travel_to("2027-01-02T00:30:00Z".parse::<Timestamp>()?);
    assert_eq!(trip.state().await?, SeatState::Held);

    app.get("/payments")
        .acting_as(&trip.marco)
        .await
        .assert_inertia()
        .component("payments/Index")
        .has_count("waiting", 1)
        .equals("waiting.0.booking.lead_guest", "Ana Cruz");
    trip.post(&app, &format!("/payments/{}/acceptance", payment.id), json!({}))
        .await
        .assert_redirect();
    assert_eq!(trip.state().await?, SeatState::Confirmed);
    let email = last_email().await?;
    assert_eq!(email.kind, GuestEmailKind::PaymentAccepted);
    assert!(
        email.message.contains("₱750.00") && email.message.contains("confirmed"),
        "{}",
        email.message
    );
    assert!(
        email
            .message
            .contains("₱1,750.00 is left to pay, by Monday, January 25, 2027."),
        "{}",
        email.message
    );

    app.get(format!("/bookings/{}", trip.booking.id))
        .acting_as(&trip.marco)
        .await
        .assert_inertia()
        .equals("payments.money.left_centavos", 175_000)
        .equals("payments.money.due_now_centavos", 0);

    Ok(())
}

#[laravel::test]
async fn one_payment_never_counts_twice(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.send(&app, json!({})).await?.assert_redirect();
    // The same receipt again, written another way...
    trip.send(&app, json!({ "reference": "1234567890123" }))
        .await?
        .assert_invalid(&["reference"]);

    let payment = last_payment().await?;
    let accept = format!("/payments/{}/acceptance", payment.id);
    trip.post(&app, &accept, json!({})).await.assert_redirect();
    trip.post(&app, &accept, json!({})).await.assert_invalid(&["status"]);
    trip.post(
        &app,
        &format!("/payments/{}/refusal", payment.id),
        json!({ "reason": "No" }),
    )
    .await
    .assert_invalid(&["status"]);

    // The same receipt for another booking looks fine to the guest, and never to the office...
    let other = Trip {
        booking: create!(Booking::factory() { departure: &trip.departure, downpayment_percent: 30 }).await?,
        company: trip.company.clone(),
        departure: trip.departure.clone(),
        marco: trip.marco.clone(),
    };
    guest(&other.booking, "Eve").await?;
    other.send(&app, json!({})).await?.assert_redirect();
    other
        .post(
            &app,
            &format!("/payments/{}/acceptance", last_payment().await?.id),
            json!({}),
        )
        .await
        .assert_invalid(&["status"]);
    assert_eq!(other.state().await?, SeatState::Held);
    other
        .record(&app, json!({ "way": "GCash", "reference": "1234567890123" }))
        .await
        .assert_invalid(&["reference"]);

    let accepted = Payment::query()
        .filter(Payment::status.eq(PaymentStatus::Accepted))
        .count()
        .await?;
    assert_eq!(accepted, 1);

    Ok(())
}

#[laravel::test]
async fn an_accepted_payment_can_never_be_changed(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.record(&app, json!({})).await.assert_redirect();
    let id = last_payment().await?.id;

    for change in [
        "UPDATE payments SET amount_centavos = 1 WHERE id = $1",
        "UPDATE payments SET status = 'refused' WHERE id = $1",
        "UPDATE payments SET kind = 'refund' WHERE id = $1",
    ] {
        let changed = db::transaction(async |tx| tx.query(change).bind(id as i64).statement().await).await;
        assert!(changed.is_err(), "{change}");
    }

    let deleted = tenancy::within(tenancy::Tenant::Company(trip.company.id), async || {
        Payment::query().filter(Payment::id.eq(id)).delete().await
    })
    .await;
    assert!(deleted.is_err());

    Ok(())
}

#[laravel::test]
async fn money_for_seats_that_are_gone_never_sells_them_twice(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.send(&app, json!({})).await?.assert_redirect();
    let payment = last_payment().await?;
    app.travel_to("2027-01-04T01:00:00Z".parse::<Timestamp>()?);
    let others = create!(Booking::factory() { departure: &trip.departure }).await?;
    Guest::factory()
        .confirmed()
        .for_(Guest::booking, &others)
        .count(2)
        .create()
        .await?;

    trip.post(&app, &format!("/payments/{}/acceptance", payment.id), json!({}))
        .await
        .assert_redirect();
    assert_eq!(trip.state().await?, SeatState::Expired);
    assert_eq!(last_payment().await?.status, PaymentStatus::Accepted);
    let email = last_email().await?;
    assert!(email.message.contains("someone else has them now"), "{}", email.message);
    assert!(!email.message.contains("confirmed"), "{}", email.message);

    Ok(())
}

#[laravel::test]
async fn less_than_the_downpayment_confirms_nothing(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.record(&app, json!({ "amount_centavos": 74_900 }))
        .await
        .assert_redirect();
    assert_eq!(trip.state().await?, SeatState::Held);
    trip.record(&app, json!({ "amount_centavos": 100 }))
        .await
        .assert_redirect();
    assert_eq!(trip.state().await?, SeatState::Confirmed);

    trip.record(&app, json!({ "amount_centavos": 175_000 }))
        .await
        .assert_redirect();
    assert!(last_email().await?.message.contains("Everything is paid."));
    assert_eq!(trip.link().await?, None);

    Ok(())
}

#[laravel::test]
async fn an_added_guest_is_paid_for_and_confirmed(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.record(&app, json!({})).await.assert_redirect();
    let added = create!(Guest::factory() {
        booking: &trip.booking,
        held_until: "2027-01-02T01:00:00Z".parse::<Timestamp>()?,
    })
    .await?;
    app.get(trip.link().await?.unwrap())
        .await
        .assert_inertia()
        .equals("money.owed_centavos", 500_000)
        .equals("money.due_now_centavos", 75_000);

    trip.send(&app, json!({})).await?.assert_redirect();
    let accept = format!("/payments/{}/acceptance", last_payment().await?.id);
    trip.post(&app, &accept, json!({})).await.assert_redirect();
    assert!(Guest::find_or_fail(added.id).await?.confirmed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_refused_payment_says_why_and_can_be_sent_again(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.send(&app, json!({})).await?.assert_redirect();
    let refusal = format!("/payments/{}/refusal", last_payment().await?.id);
    trip.post(&app, &refusal, json!({})).await.assert_invalid(&["reason"]);
    trip.post(&app, &refusal, json!({ "reason": "The number is from another day." }))
        .await
        .assert_redirect();

    let email = last_email().await?;
    assert_eq!(email.kind, GuestEmailKind::PaymentRefused);
    assert!(email.message.contains("The number is from another day."));
    trip.send(&app, json!({})).await?.assert_redirect();
    assert_eq!(last_payment().await?.status, PaymentStatus::Waiting);

    Ok(())
}

#[laravel::test]
async fn a_payment_needs_a_receipt_a_known_way_and_a_day_that_has_come(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.send(&app, json!({ "reference": null }))
        .await?
        .assert_invalid(&["proof"]);
    trip.send(&app, json!({ "way": "Seashells" }))
        .await?
        .assert_invalid(&["way"]);
    trip.send(&app, json!({ "paid_on": "2027-01-02" }))
        .await?
        .assert_invalid(&["paid_on"]);
    trip.send(&app, json!({ "paid_on": "2025-01-02" }))
        .await?
        .assert_invalid(&["paid_on"]);
    trip.send(&app, json!({ "amount_centavos": 0 }))
        .await?
        .assert_invalid(&["amount_centavos"]);
    trip.record(&app, json!({ "way": "Seashells" }))
        .await
        .assert_invalid(&["way"]);
    assert_eq!(Payment::query().count().await?, 0);

    for number in ["1", "2", "3"] {
        trip.send(&app, json!({ "reference": number })).await?.assert_redirect();
    }

    trip.send(&app, json!({ "reference": "4" }))
        .await?
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_refund_is_never_more_than_what_was_paid(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.record(&app, json!({ "amount_centavos": 250_000 }))
        .await
        .assert_redirect();
    let refunds = format!("/bookings/{}/refunds", trip.booking.id);
    let form = |amount: i64| json!({ "way": "GCash", "amount_centavos": amount, "paid_on": "2027-01-01" });
    trip.post(&app, &refunds, form(250_001))
        .await
        .assert_invalid(&["amount_centavos"]);
    trip.post(&app, &refunds, form(200_000)).await.assert_redirect();
    trip.post(&app, &refunds, form(50_001))
        .await
        .assert_invalid(&["amount_centavos"]);

    assert_eq!(last_payment().await?.kind, PaymentKind::Refund);
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::RefundRecorded))
        .first_or_fail()
        .await?;
    assert_eq!(entry.actor_id, Some(trip.marco.id));

    Ok(())
}

#[laravel::test]
async fn guests_hear_once_that_the_rest_is_due(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.record(&app, json!({})).await.assert_redirect();
    let reminders = async || {
        app.job(SendReminders).await.assert_succeeded();

        GuestEmail::query()
            .filter(GuestEmail::kind.eq(GuestEmailKind::BalanceDue))
            .count()
            .await
    };
    app.travel_to("2027-01-21T01:00:00Z".parse::<Timestamp>()?);
    assert_eq!(reminders().await?, 0);
    app.travel_to("2027-01-22T01:00:00Z".parse::<Timestamp>()?);
    assert_eq!(reminders().await?, 1);
    assert_eq!(reminders().await?, 1);

    let mut email = last_email().await?;
    email
        .load(GuestEmail::booking.with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        )))
        .await?;
    let mail = tenancy::within(tenancy::Tenant::Company(trip.company.id), async || {
        GuestMail::about(&email, None).await
    })
    .await?;
    assert!(mail.pay_url.is_some());

    Ok(())
}

#[laravel::test]
async fn an_admin_says_how_guests_pay(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let admin = User::factory().admin().create().await?;
    let ways = "/settings/payments/ways";
    let bank = json!({ "name": "BDO", "account_name": "Red Carabao", "account_number": "0012 3456" });
    app.post(ways)
        .json(bank.clone())
        .acting_as(&trip.marco)
        .await
        .assert_forbidden();
    app.post(ways)
        .json(bank.clone())
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.post(ways)
        .json(bank)
        .acting_as(&admin)
        .await
        .assert_invalid(&["name"]);
    app.post(ways)
        .json(json!({ "name": "Maya" }))
        .acting_as(&admin)
        .await
        .assert_invalid(&["account_number"]);
    app.post(ways)
        .json(json!({ "name": "cash", "account_number": "1" }))
        .acting_as(&admin)
        .await
        .assert_invalid(&["name"]);
    app.get("/settings/payments")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("ways", 2);

    let gcash = PaymentWay::query()
        .filter(PaymentWay::name.eq("GCash"))
        .first_or_fail()
        .await?;
    let edit = format!("{ways}/{}", gcash.id);
    app.get(&edit)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("way.name", "GCash");
    app.post(&edit)
        .json(json!({ "name": "GCash", "account_number": "0999 555 0000" }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::PaymentWayUpdated);
    assert_eq!(entry.before.unwrap()["account_number"], "0917 555 0123");

    app.post(format!("{edit}/retirement"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.get(trip.link().await?.unwrap())
        .await
        .assert_inertia()
        .has_count("ways", 1)
        .equals("ways.0.name", "BDO");
    app.delete(format!("{edit}/retirement"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.get(trip.link().await?.unwrap())
        .await
        .assert_inertia()
        .has_count("ways", 2);

    let settings = "/settings/payments";
    app.put(settings)
        .json(json!({ "balance_due_days": 366 }))
        .acting_as(&admin)
        .await
        .assert_invalid(&["balance_due_days"]);
    app.put(settings)
        .json(json!({ "balance_due_days": 14 }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(Company::find_or_fail(trip.company.id).await?.balance_due_days, 14);

    Ok(())
}

#[laravel::test]
async fn a_company_that_says_nothing_about_paying_shows_nothing(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    update!(PaymentWay::query() { retired_at: laravel::now() }).await?;
    assert_eq!(trip.link().await?, None);

    Ok(())
}

#[laravel::test]
async fn only_the_office_opens_a_receipt_and_a_qr_code_can_be_replaced(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let disk = storage::fake("local")?;
    let form = [
        ("way", "GCash"),
        ("amount_centavos", "75000"),
        ("paid_on", "2027-01-01"),
    ];
    let link = trip.link().await?.unwrap();
    app.post(&link)
        .form(form)
        .attach("proof", Attachment::from_data(b"words".to_vec(), "receipt.png"))
        .await
        .assert_invalid(&["proof"]);
    app.post(&link)
        .form(form)
        .attach("proof", Attachment::fake_image("receipt.png", 600, 1200))
        .await
        .assert_redirect_to(&link);

    let payment = last_payment().await?;
    let name = payment.proof.as_ref().unwrap().name.clone();
    let receipt = format!("/payments/{}/proof", payment.id);
    let shown = app.get(&receipt).acting_as(&trip.marco).await;
    shown.assert_ok();
    assert_eq!(shown.header("cache-control"), Some("private, no-store"));
    let guide = create!(User::factory() { role: Role::FieldStaff }).await?;
    app.get(&receipt).acting_as(&guide).await.assert_forbidden();

    for page in ["/payments".to_owned(), format!("/bookings/{}", trip.booking.id)] {
        let page = app.get(page).acting_as(&trip.marco).await.text();
        assert!(page.contains("has_proof") && !page.contains(&name));
    }

    assert!(!app.get(&link).await.text().contains(&name));

    // Another code takes the place of the first one, and its picture goes...
    let admin = User::factory().admin().create().await?;
    let gcash = PaymentWay::query().first_or_fail().await?;
    let edit = format!("/settings/payments/ways/{}", gcash.id);
    let code = async || -> laravel::Result<Option<String>> {
        let way = PaymentWay::find_or_fail(gcash.id).await?;

        Ok(way
            .code
            .map(|code| format!("companies/{}/{}", trip.company.id, code.files().pop().unwrap())))
    };
    let upload = async || {
        app.post(&edit)
            .form([("name", "GCash")])
            .attach("code", Attachment::fake_image("code.png", 600, 600))
            .acting_as(&admin)
            .await
            .assert_redirect_to("/settings/payments");
        code().await
    };
    let first = upload().await?.unwrap();
    disk.assert_exists(&first).await;
    let second = upload().await?.unwrap();
    disk.assert_missing(&first).await;
    disk.assert_exists(&second).await;
    app.post(&edit)
        .json(json!({ "name": "GCash", "account_number": "0917", "removes_code": true }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    disk.assert_missing(&second).await;
    assert_eq!(code().await?, None);

    // Nobody keeps the receipt when the guests are forgotten, and the amount stays...
    trip.post(&app, &format!("/payments/{}/acceptance", payment.id), json!({}))
        .await
        .assert_redirect();
    let file = format!(
        "companies/{}/{}",
        trip.company.id,
        payment.proof.unwrap().files().pop().unwrap()
    );
    disk.assert_exists(&file).await;
    app.travel_to("2027-03-01T01:00:00Z".parse::<Timestamp>()?);
    app.delete("/settings/guest-details")
        .json(json!({ "search": "ana@example.com" }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    disk.assert_missing(&file).await;
    let kept = last_payment().await?;
    assert!(kept.proof.is_none());
    assert_eq!((kept.amount_centavos, kept.status), (75_000, PaymentStatus::Accepted));
    app.get(&receipt).acting_as(&trip.marco).await.assert_not_found();

    Ok(())
}
