//! W13.9: gift vouchers. One works once the company has the money, and every peso on it pays once.

use app::actions::{self, guest_details};
use app::jobs::{FollowOnlinePayments, ForgetUnpaidVouchers};
use app::mail::{GiftVoucherMail, StaffAlert};
use app::models::{
    AuditLog, Booking, Company, Departure, DepartureStatus, GiftVoucher, GiftVoucherStatus, Guest, GuestEmail,
    OnlinePayment, OnlinePaymentStatus, Payment, PaymentKind, PaymentStatus, PaymentWay, SeatState, User,
};
use app::tenancy::{self, Tenant};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};
use laravel::{db, mail};
use serde_json::Value;

/// Every test starts on 1 January 2027 at 9:00 in the Philippines, at a company that sells gift vouchers. Ana holds one
/// of two seats on a trip of 1 February until the evening. She owes ₱2,500, and 30% of it secures her seat.
struct Shop {
    company: Company,
    departure: Departure,
    booking: Booking,
    marco: User,
    admin: User,
}

async fn shop(app: &Application) -> laravel::Result<Shop> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "office@example.com",
        sells_gift_vouchers: true
    })
    .await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    create!(PaymentWay::factory() { name: "GCash" }).await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
        capacity: 2,
        min_pax: 1,
    })
    .await?;
    let booking = book(&departure, "Ana").await?;

    Ok(Shop {
        company,
        departure,
        booking,
        marco: User::factory().create().await?,
        admin: User::factory().admin().create().await?,
    })
}

async fn book(departure: &Departure, name: &str) -> laravel::Result<Booking> {
    let booking =
        create!(Booking::factory() { departure: departure, downpayment_percent: 30, balance_due_days: 7 }).await?;
    create!(Guest::factory().lead() {
        booking: &booking,
        first_name: name,
        email: format!("{}@example.com", name.to_lowercase()),
        held_until: "2027-01-01T10:00:00Z".parse::<Timestamp>()?,
    })
    .await?;

    Ok(booking)
}

impl Shop {
    async fn inside<T>(&self, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
        tenancy::within(Tenant::Company(self.company.id), work).await
    }

    async fn order(&self, app: &Application, changes: Value) -> TestResponse {
        let mut form = json!({
            "amount_centavos": 300_000,
            "for_name": "Lola Ines",
            "message": "Happy birthday!",
            "buyer_name": "Ben Reyes",
            "buyer_email": "Ben@example.com",
        });
        form.as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());

        app.post("/gift-vouchers").json(form).await
    }

    async fn post(&self, app: &Application, path: &str, form: Value) -> TestResponse {
        app.post(path).json(form).acting_as(&self.marco).await
    }

    async fn link_of(&self, voucher: &GiftVoucher) -> laravel::Result<String> {
        self.inside(async || actions::gift_vouchers::link(voucher).await).await
    }

    /// Where the guest types a code.
    async fn use_link(&self, app: &Application, booking: &Booking) -> laravel::Result<String> {
        let link = self
            .inside(async || {
                let booking = Booking::query()
                    .with((Booking::guests, Booking::payments, Booking::departure))
                    .find_or_fail(booking.id)
                    .await?;

                actions::payments::link(&booking).await
            })
            .await?
            .expect("something is left to pay");
        let page = app.get(link).await;

        Ok(page
            .assert_inertia()
            .prop("voucher_action")
            .and_then(Value::as_str)
            .expect("a voucher can pay")
            .to_owned())
    }

    async fn state(&self) -> laravel::Result<SeatState> {
        let mut booking = Booking::find_or_fail(self.booking.id).await?;
        booking.load(Booking::guests).await?;

        Ok(booking.state())
    }
}

async fn reload(voucher: &GiftVoucher) -> laravel::Result<GiftVoucher> {
    GiftVoucher::find_or_fail(voucher.id).await
}

/// Nothing that stays forever may hold a code.
async fn assert_no_history_has(voucher: &GiftVoucher) -> laravel::Result<()> {
    for entry in AuditLog::query().get().await? {
        let text = serde_json::to_string(&entry)?;
        assert!(
            !text.contains(&voucher.code) && !text.contains(&voucher.written_code()),
            "{text}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn someone_buys_a_voucher_by_transfer(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let mail = mail::fake();
    app.get("/gift-vouchers")
        .await
        .assert_inertia()
        .component("public/GiftVouchers")
        .equals("is_on_sale", true);

    for (changes, field) in [
        (json!({ "amount_centavos": 49_900 }), "amount_centavos"),
        (json!({ "amount_centavos": 10_000_100 }), "amount_centavos"),
        (json!({ "buyer_email": "ben" }), "buyer_email"),
        (json!({ "website": "spam" }), "status"),
    ] {
        shop.order(&app, changes).await.assert_invalid(&[field]);
    }

    let response = shop.order(&app, json!({})).await;
    let voucher = GiftVoucher::query().sole().await?;
    let link = shop.link_of(&voucher).await?;
    response.assert_redirect_to(&link);
    app.get(link.split('?').next().unwrap()).await.assert_forbidden();
    // Nobody sees a code that isn't paid, and it pays for nothing...
    app.get(&link)
        .await
        .assert_inertia()
        .component("public/MyGiftVoucher")
        .equals("status", "unpaid")
        .equals("code", Value::Null)
        .equals("ways.0.name", "GCash");
    mail.assert_queued_where::<GiftVoucherMail>(|email| email.subject() == "Pay for your gift voucher");
    app.post("/gift-vouchers/balance")
        .json(json!({ "code": voucher.code }))
        .await
        .assert_invalid(&["code"]);

    let receipt = json!({ "way": "GCash", "paid_on": "2027-01-01", "reference": "1234 567" });
    for (changes, field) in [
        (json!({ "reference": null }), "proof"),
        (json!({ "way": "Seashells" }), "way"),
        (json!({ "paid_on": "2027-01-02" }), "paid_on"),
        (json!({ "paid_on": "2025-01-02" }), "paid_on"),
    ] {
        let mut form = receipt.clone();
        form.as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());
        app.post(&link).json(form).await.assert_invalid(&[field]);
    }

    app.post(&link).json(receipt.clone()).await.assert_redirect_to(&link);
    app.post(&link).json(receipt.clone()).await.assert_invalid(&["status"]);
    mail.assert_queued_where::<StaffAlert>(|email| email.subject() == "A gift voucher to check");
    app.get("/payments")
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .has_count("vouchers", 1)
        .equals("auth.payments_waiting", 1);

    // The office can't find it, so the buyer sends it once more...
    let path = format!("/vouchers/{}", voucher.id);
    shop.post(
        &app,
        &format!("{path}/refusal"),
        json!({ "reason": "No payment with this number." }),
    )
    .await
    .assert_redirect();
    app.get(&link)
        .await
        .assert_inertia()
        .equals("refusal_reason", "No payment with this number.")
        .equals("status", "unpaid");
    app.post(&link).json(receipt).await.assert_redirect_to(&link);
    shop.post(&app, &format!("{path}/acceptance"), json!({}))
        .await
        .assert_redirect();
    shop.post(&app, &format!("{path}/acceptance"), json!({}))
        .await
        .assert_invalid(&["status"]);

    let voucher = reload(&voucher).await?;
    assert_eq!(voucher.status, GiftVoucherStatus::Active);
    mail.assert_queued_where::<GiftVoucherMail>(|email| email.subject() == "Your gift voucher from Red Carabao");
    app.get(&link)
        .await
        .assert_inertia()
        .equals("code", voucher.written_code().as_str())
        .equals("left_centavos", 300_000);

    assert_no_history_has(&voucher).await
}

#[laravel::test]
async fn someone_buys_a_voucher_online(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    app.post("/settings/payments/online")
        .json(json!({ "provider": "practice" }))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    shop.order(&app, json!({})).await.assert_redirect();
    let voucher = GiftVoucher::query().sole().await?;
    let link = shop.link_of(&voucher).await?;
    let page = app.get(&link).await;
    let action = page
        .assert_inertia()
        .prop("online.action")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    let open = async || {
        let response = app.post(&action).json(json!({})).header("x-inertia", "true").await;

        response.header("x-inertia-location").expect("another site").to_owned()
    };
    let page = open().await;
    // Pressing it again opens the same page, so nobody pays on two...
    assert_eq!(open().await, page);
    app.get(&page).await.assert_inertia().equals("amount_centavos", 300_000);

    let back = app
        .post(&page)
        .json(json!({ "pays": false }))
        .header("x-inertia", "true")
        .await;
    let back = back.header("x-inertia-location").unwrap().to_owned();
    app.get(back.split('?').next().unwrap()).await.assert_forbidden();
    app.get(&back).await.assert_redirect_to(&link);
    assert_eq!(reload(&voucher).await?.status, GiftVoucherStatus::Unpaid);

    let mail = mail::fake();
    app.post(&page).json(json!({ "pays": true })).await;

    for _ in 0..3 {
        app.get(&back).await.assert_redirect_to(&link);
    }

    app.job(FollowOnlinePayments).await.assert_succeeded();
    let voucher = reload(&voucher).await?;
    assert_eq!(voucher.status, GiftVoucherStatus::Active);
    assert_eq!(voucher.way.as_deref(), Some("Practice (online)"));
    assert_eq!(mail.queued::<GiftVoucherMail>().len(), 1);
    mail.assert_queued_where::<StaffAlert>(|email| email.subject() == "You sold a gift voucher");
    // It is money of the voucher, and of no booking...
    assert_eq!(Payment::query().count().await?, 0);

    app.post(&action).json(json!({})).await.assert_invalid(&["status"]);

    assert_no_history_has(&voucher).await
}

#[laravel::test]
async fn a_voucher_that_is_paid_twice_reaches_the_office(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    app.post("/settings/payments/online")
        .json(json!({ "provider": "practice" }))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    shop.order(&app, json!({})).await.assert_redirect();
    let voucher = GiftVoucher::query().sole().await?;
    let started = shop
        .inside(async || actions::online_payments::start_for_voucher(voucher.id).await)
        .await?;
    let actions::online_payments::Started::Page(page) = started else {
        panic!("the page opens");
    };
    app.post(&page).json(json!({ "pays": true })).await;

    // They also sent a receipt, and the office took it...
    let mut voucher = voucher;
    update!(voucher {
        status: GiftVoucherStatus::Active,
        way: "GCash",
        paid_on: date(2027, 1, 1)
    })
    .await?;
    let mail = mail::fake();
    app.job(FollowOnlinePayments).await.assert_succeeded();
    mail.assert_queued_where::<StaffAlert>(|email| email.subject() == "A gift voucher may be paid twice");
    let online = OnlinePayment::query().sole().await?;
    assert_eq!(online.status, OnlinePaymentStatus::Paid);
    assert_eq!(reload(&voucher).await?.way.as_deref(), Some("GCash"));

    Ok(())
}

#[laravel::test]
async fn a_voucher_pays_for_a_booking_and_keeps_the_rest(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let voucher = create!(GiftVoucher::factory() { amount_centavos: 300_000 }).await?;
    let link = shop.use_link(&app, &shop.booking).await?;
    app.post(link.split('?').next().unwrap())
        .json(json!({ "code": voucher.code }))
        .await
        .assert_forbidden();
    app.post(&link)
        .json(json!({ "code": "ABCD-EFGH-JKLM" }))
        .await
        .assert_invalid(&["code"]);

    // However they type it...
    let typed = voucher.written_code().to_lowercase().replace('-', " ");
    app.post(&link)
        .json(json!({ "code": typed }))
        .await
        .assert_redirect()
        .assert_valid(&[]);
    let payment = Payment::query().sole().await?;
    assert_eq!(
        (payment.amount_centavos, payment.status, payment.way.as_str()),
        (250_000, PaymentStatus::Accepted, "Gift voucher")
    );
    assert_eq!(payment.reference.as_deref(), Some(voucher.reference.as_str()));
    assert_eq!(shop.state().await?, SeatState::Confirmed);
    assert_eq!(reload(&voucher).await?.left_centavos(), 50_000);
    let email = GuestEmail::query()
        .order_by(GuestEmail::id.desc())
        .first_or_fail()
        .await?;
    assert!(email.message.contains("Everything is paid."), "{}", email.message);

    // Nothing is left to pay, so a second press takes nothing...
    app.post(&link)
        .json(json!({ "code": voucher.code }))
        .await
        .assert_invalid(&["code"]);
    assert_eq!(reload(&voucher).await?.left_centavos(), 50_000);

    // The rest pays a part of the next booking, and doesn't secure it...
    let next = book(&shop.departure, "Lea").await?;
    let link = shop.use_link(&app, &next).await?;
    app.post(&link)
        .json(json!({ "code": voucher.code }))
        .await
        .assert_valid(&[]);
    assert_eq!(reload(&voucher).await?.left_centavos(), 0);
    let mut next = Booking::find_or_fail(next.id).await?;
    next.load(Booking::guests).await?;
    assert_eq!(next.state(), SeatState::Held);

    app.post(&link)
        .json(json!({ "code": voucher.code }))
        .await
        .assert_invalid(&["code"]);

    assert_no_history_has(&voucher).await
}

#[laravel::test]
async fn a_voucher_never_expires(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let voucher = create!(GiftVoucher::factory() { amount_centavos: 100_000 }).await?;
    app.travel_to("2041-01-01T01:00:00Z".parse::<Timestamp>()?);
    app.job(ForgetUnpaidVouchers).await.assert_succeeded();
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        departs_on: date(2041, 2, 1),
        decision_on: date(2041, 1, 25),
    })
    .await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    create!(Guest::factory().lead() {
        booking: &booking,
        held_until: laravel::now().timestamp() + 1.hour()
    })
    .await?;
    let link = shop.use_link(&app, &booking).await?;
    app.post(&link)
        .json(json!({ "code": voucher.code }))
        .await
        .assert_valid(&[]);
    assert_eq!(reload(&voucher).await?.left_centavos(), 0);

    Ok(())
}

#[laravel::test]
async fn nothing_is_taken_when_the_seats_are_gone(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let voucher = create!(GiftVoucher::factory() { amount_centavos: 300_000 }).await?;
    let link = shop.use_link(&app, &shop.booking).await?;
    app.travel_to("2027-01-02T01:00:00Z".parse::<Timestamp>()?);
    let use_as_guest = async || app.post(&link).json(json!({ "code": voucher.code })).await;
    use_as_guest().await.assert_invalid(&["code"]);

    // Others have both seats now, and the office tries it for the guest...
    let others = create!(Booking::factory() { departure: &shop.departure }).await?;
    Guest::factory()
        .confirmed()
        .for_(Guest::booking, &others)
        .count(2)
        .create()
        .await?;
    let path = format!("/bookings/{}/voucher-payments", shop.booking.id);
    let emails = GuestEmail::query().count().await?;
    shop.post(&app, &path, json!({ "code": voucher.code }))
        .await
        .assert_invalid(&["code"]);
    assert_eq!(reload(&voucher).await?.used_centavos, 0);
    assert_eq!(Payment::query().count().await?, 0);
    assert_eq!(GuestEmail::query().count().await?, emails);

    // Once a seat is free, it works...
    Guest::query().filter(Guest::booking_id.eq(others.id)).delete().await?;
    shop.post(&app, &path, json!({ "code": voucher.code }))
        .await
        .assert_valid(&[]);
    assert_eq!(shop.state().await?, SeatState::Confirmed);

    Ok(())
}

#[laravel::test]
async fn what_a_voucher_paid_goes_back_onto_it_and_never_out_as_cash(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let voucher = create!(GiftVoucher::factory() { amount_centavos: 200_000 }).await?;
    let path = |end: &str| format!("/bookings/{}/{end}", shop.booking.id);
    shop.post(&app, &path("voucher-payments"), json!({ "code": voucher.code }))
        .await
        .assert_valid(&[]);
    let cash = |amount: i64| json!({ "way": "Cash", "amount_centavos": amount, "paid_on": "2027-01-01" });
    shop.post(&app, &path("payments"), cash(50_000)).await.assert_valid(&[]);
    app.get(format!("/bookings/{}", shop.booking.id))
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .equals("payments.voucher_refund_centavos", 200_000)
        .equals("payments.refund_centavos", 50_000);

    shop.post(&app, &path("refunds"), cash(50_001))
        .await
        .assert_invalid(&["amount_centavos"]);
    shop.post(&app, &path("refunds"), cash(50_000)).await.assert_valid(&[]);
    shop.post(&app, &path("voucher-refunds"), json!({ "amount_centavos": 200_001 }))
        .await
        .assert_invalid(&["amount_centavos"]);
    shop.post(&app, &path("voucher-refunds"), json!({ "amount_centavos": 90_000 }))
        .await
        .assert_valid(&[]);
    // Pressing it twice gives it back once...
    shop.post(&app, &path("voucher-refunds"), json!({ "amount_centavos": 90_000 }))
        .await
        .assert_invalid(&["status"]);
    assert_eq!(reload(&voucher).await?.left_centavos(), 90_000);
    let refund = Payment::query().order_by(Payment::id.desc()).first_or_fail().await?;
    assert_eq!(
        (refund.kind, refund.gift_voucher_id),
        (PaymentKind::Refund, Some(voucher.id))
    );
    let email = GuestEmail::query()
        .order_by(GuestEmail::id.desc())
        .first_or_fail()
        .await?;
    assert!(
        email.message.contains("₱900.00 back on the gift voucher"),
        "{}",
        email.message
    );

    // A Manager stops at the company's limit here too...
    let mut company = shop.company.clone();
    update!(company {
        refund_limit_centavos: 150_000
    })
    .await?;
    shop.post(&app, &path("voucher-refunds"), json!({ "amount_centavos": 100_000 }))
        .await
        .assert_invalid(&["amount_centavos"]);

    Ok(())
}

#[laravel::test]
async fn two_vouchers_on_one_booking_each_get_their_own_back(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let first = create!(GiftVoucher::factory() { amount_centavos: 100_000 }).await?;
    let second = create!(GiftVoucher::factory() { amount_centavos: 100_000 }).await?;
    let path = |end: &str| format!("/bookings/{}/{end}", shop.booking.id);

    for voucher in [&first, &second] {
        shop.post(&app, &path("voucher-payments"), json!({ "code": voucher.code }))
            .await
            .assert_valid(&[]);
    }

    shop.post(&app, &path("voucher-refunds"), json!({ "amount_centavos": 130_000 }))
        .await
        .assert_valid(&[]);
    assert_eq!(reload(&first).await?.left_centavos(), 100_000);
    assert_eq!(reload(&second).await?.left_centavos(), 30_000);

    Ok(())
}

#[laravel::test]
async fn the_office_sells_finds_and_takes_back_a_voucher(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let mail = mail::fake();
    app.get("/vouchers/create")
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .component("vouchers/Create")
        .equals("ways.0", "Cash");
    let form = json!({
        "amount_centavos": 500_000,
        "for_name": "Lola Ines",
        "buyer_name": "Ben Reyes",
        "buyer_email": "ben@example.com",
        "way": "GCash",
        "paid_on": "2027-01-01",
        "payment_number": "777",
    });
    let response = shop.post(&app, "/vouchers", form.clone()).await;
    let voucher = GiftVoucher::query().sole().await?;
    let page = format!("/vouchers/{}", voucher.id);
    response.assert_redirect_to(&page);
    assert_eq!(voucher.added_by.as_deref(), Some(shop.marco.name.as_str()));
    mail.assert_queued_to::<GiftVoucherMail>("ben@example.com");

    // The same transfer pays for one voucher, and for no booking too...
    shop.post(&app, "/vouchers", form.clone())
        .await
        .assert_invalid(&["payment_number"]);
    shop.post(
        &app,
        &format!("/bookings/{}/payments", shop.booking.id),
        json!({ "way": "GCash", "amount_centavos": 75_000, "paid_on": "2027-01-01", "reference": "7 7 7" }),
    )
    .await
    .assert_invalid(&["reference"]);
    let mut again = form;
    again["payment_number"] = Value::Null;
    shop.post(&app, "/vouchers", again.clone())
        .await
        .assert_invalid(&["status"]);
    again["way"] = json!("Seashells");
    shop.post(&app, "/vouchers", again).await.assert_invalid(&["way"]);

    app.get("/vouchers?search=ines")
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .has_count("vouchers.data", 1)
        .equals("left_centavos", 500_000)
        .equals("in_use", 1);
    app.get("/vouchers?search=nobody")
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .has_count("vouchers.data", 0);
    // A code leads to its voucher, and a name to the list...
    shop.post(&app, "/vouchers/lookup", json!({ "search": voucher.written_code() }))
        .await
        .assert_redirect_to(&page);
    shop.post(&app, "/vouchers/lookup", json!({ "search": "Lola Ines" }))
        .await
        .assert_redirect_to("/vouchers?search=Lola+Ines");
    app.get(&page)
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .component("vouchers/Show")
        .equals("voucher.code", voucher.written_code().as_str())
        .has_count("uses", 0);

    shop.post(&app, &format!("{page}/email"), json!({}))
        .await
        .assert_redirect();
    assert_eq!(mail.queued::<GiftVoucherMail>().len(), 2);

    // Above the limit only an Admin gives money back, and never for a voucher in use...
    let mut company = shop.company.clone();
    update!(company {
        refund_limit_centavos: 100_000
    })
    .await?;
    let back = json!({ "way": "GCash", "returned_on": "2027-01-01" });
    let path = format!("{page}/return");
    shop.post(&app, &path, back.clone()).await.assert_invalid(&["status"]);
    let as_admin = async |form: Value| app.post(&path).json(form).acting_as(&shop.admin).await;
    let used = format!("/bookings/{}/voucher-payments", shop.booking.id);
    shop.post(&app, &used, json!({ "code": voucher.code }))
        .await
        .assert_valid(&[]);
    app.get(&page)
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .has_count("uses", 1)
        .equals("uses.0.booking.id", shop.booking.id);
    as_admin(back.clone()).await.assert_invalid(&["status"]);
    app.post(format!("/bookings/{}/voucher-refunds", shop.booking.id))
        .json(json!({ "amount_centavos": 250_000 }))
        .acting_as(&shop.admin)
        .await
        .assert_valid(&[]);
    as_admin(json!({ "way": "GCash", "returned_on": "2027-01-02" }))
        .await
        .assert_invalid(&["returned_on"]);
    as_admin(back.clone()).await.assert_valid(&[]);
    assert_eq!(reload(&voucher).await?.status, GiftVoucherStatus::Returned);
    as_admin(back).await.assert_invalid(&["status"]);

    // The code is dead...
    app.post("/gift-vouchers/balance")
        .json(json!({ "code": voucher.code }))
        .await
        .assert_invalid(&["code"]);
    shop.post(&app, &format!("{page}/email"), json!({}))
        .await
        .assert_invalid(&["status"]);

    assert_no_history_has(&voucher).await
}

#[laravel::test]
async fn whoever_has_the_code_sees_what_is_left(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let mut company = shop.company.clone();
    let voucher = create!(GiftVoucher::factory() { amount_centavos: 300_000, used_centavos: 100_000 }).await?;
    let ask = async |code: &str| app.post("/gift-vouchers/balance").json(json!({ "code": code })).await;
    ask(&voucher.code).await.assert_redirect().assert_valid(&[]);

    // The company stopped selling them, and this one still works...
    update!(company {
        sells_gift_vouchers: false
    })
    .await?;
    app.get("/gift-vouchers")
        .await
        .assert_inertia()
        .equals("is_on_sale", false)
        .equals("site.has.gift_vouchers", true);
    shop.order(&app, json!({})).await.assert_not_found();

    // Nobody finds a code by trying...
    for _ in 0..19 {
        ask("ABCD").await.assert_invalid(&["code"]);
    }

    ask(&voucher.code).await.assert_invalid(&["code"]);

    Ok(())
}

#[laravel::test]
async fn a_company_without_vouchers_never_sees_any_of_it(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let mut company = shop.company.clone();
    update!(company {
        sells_gift_vouchers: false
    })
    .await?;
    app.get("/gift-vouchers").await.assert_not_found();
    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.gift_vouchers", false);
    app.get("/portal")
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .equals("auth.has_vouchers", false);
    let link = shop
        .inside(async || {
            let booking = Booking::query()
                .with((Booking::guests, Booking::payments, Booking::departure))
                .find_or_fail(shop.booking.id)
                .await?;

            actions::payments::link(&booking).await
        })
        .await?
        .unwrap();
    app.get(link)
        .await
        .assert_inertia()
        .equals("voucher_action", Value::Null);

    // Selling them needs a way to be paid...
    update!(company {
        sells_gift_vouchers: true
    })
    .await?;
    update!(PaymentWay::query() {
        retired_at: laravel::now()
    })
    .await?;
    app.get("/gift-vouchers").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn orders_that_nobody_pays_are_forgotten(app: Application) -> laravel::Result<()> {
    shop(&app).await?;
    let old = GiftVoucher::factory().unpaid().create().await?;
    let paid = GiftVoucher::factory().create().await?;
    let open = GiftVoucher::factory().unpaid().create().await?;
    let page = create!(OnlinePayment::factory() { gift_voucher_id: open.id }).await?;
    let closed = create!(OnlinePayment::factory() {
        payment_account_id: page.payment_account_id,
        gift_voucher_id: old.id,
        status: OnlinePaymentStatus::Closed,
    })
    .await?;
    app.travel_to("2027-01-07T01:00:00Z".parse::<Timestamp>()?);
    app.job(ForgetUnpaidVouchers).await.assert_succeeded();
    assert_eq!(GiftVoucher::query().count().await?, 3);

    app.travel_to("2027-01-08T02:00:00Z".parse::<Timestamp>()?);
    app.job(ForgetUnpaidVouchers).await.assert_succeeded();
    let left: Vec<u64> = GiftVoucher::query()
        .order_by(GiftVoucher::id.asc())
        .get()
        .await?
        .iter()
        .map(|voucher| voucher.id)
        .collect();
    assert_eq!(left, [paid.id, open.id]);
    assert_eq!(OnlinePayment::find_or_fail(closed.id).await?.gift_voucher_id, None);
    assert_eq!(
        OnlinePayment::find_or_fail(page.id).await?.gift_voucher_id,
        Some(open.id)
    );

    Ok(())
}

#[laravel::test]
async fn the_database_guards_a_paid_voucher(app: Application) -> laravel::Result<()> {
    shop(&app).await?;
    let voucher = create!(GiftVoucher::factory() { amount_centavos: 100_000 }).await?;

    for change in [
        "used_centavos = 100001",
        "used_centavos = -1",
        "amount_centavos = 200000",
        "status = 'unpaid'",
        "code = 'EASYTOGUESS2'",
        "used_centavos = 1, status = 'returned'",
    ] {
        let sql = format!("UPDATE gift_vouchers SET {change} WHERE id = {}", voucher.id);
        let result = db::transaction(async |tx| tx.query(db::AssertSqlSafe(sql.clone())).statement().await).await;
        assert!(result.is_err(), "{change}");
    }

    Ok(())
}

#[laravel::test]
async fn a_buyers_details_are_found_and_deleted_and_the_code_still_works(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let mine = create!(GiftVoucher::factory() { message: "Enjoy", payment_number: "55" }).await?;
    let waiting = create!(GiftVoucher::factory() { status: GiftVoucherStatus::Waiting }).await?;
    let done = create!(GiftVoucher::factory() {
        buyer_email: "lea@example.com",
        used_centavos: 500_000
    })
    .await?;
    app.get("/settings/guest-details?search=BEN@example.com")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("vouchers", 2);
    app.get("/settings/guest-details/download?search=ben@example.com")
        .acting_as(&shop.admin)
        .await
        .assert_see_text("Ben Reyes")
        .assert_see_text("Enjoy");
    app.delete("/settings/guest-details")
        .json(json!({ "search": "ben@example.com" }))
        .acting_as(&shop.admin)
        .await
        .assert_valid(&[]);
    let mine = reload(&mine).await?;
    assert_eq!(
        (
            &mine.buyer_name,
            &mine.buyer_email,
            &mine.for_name,
            &mine.message,
            &mine.payment_number
        ),
        (&None, &None, &None, &None, &None)
    );
    assert_eq!(mine.status, GiftVoucherStatus::Active);
    // Someone still has to compare the receipt of the other one...
    assert!(reload(&waiting).await?.buyer_email.is_some());
    app.delete("/settings/guest-details")
        .json(json!({ "search": "ben@example.com" }))
        .acting_as(&shop.admin)
        .await
        .assert_invalid(&["search"]);

    // By itself only once a voucher is used up...
    let unused = create!(GiftVoucher::factory() { buyer_email: "lea@example.com" }).await?;
    shop.inside(async || guest_details::delete_before(date(2028, 1, 1)).await)
        .await?;
    assert_eq!(reload(&done).await?.buyer_email, None);
    assert!(reload(&unused).await?.buyer_email.is_some());

    Ok(())
}

#[laravel::test]
async fn the_money_report_counts_a_voucher_when_it_is_sold(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let used = create!(GiftVoucher::factory() { amount_centavos: 300_000, paid_on: date(2027, 1, 1) }).await?;
    create!(GiftVoucher::factory() {
        amount_centavos: 100_000,
        paid_on: date(2027, 1, 1),
        status: GiftVoucherStatus::Returned,
        returned_way: "Cash",
        returned_on: date(2027, 1, 1),
    })
    .await?;
    GiftVoucher::factory().unpaid().create().await?;
    shop.post(
        &app,
        &format!("/bookings/{}/voucher-payments", shop.booking.id),
        json!({ "code": used.code }),
    )
    .await
    .assert_valid(&[]);

    app.get("/reports/money?from=2027-01-01&to=2027-01-31")
        .acting_as(&shop.marco)
        .await
        .assert_inertia()
        .equals("sums.received_centavos", 400_000)
        .equals("sums.returned_centavos", 100_000)
        .equals("packages.0.name", "Gift vouchers")
        .has_count("packages", 1)
        .equals("vouchers_used_centavos", 250_000)
        .equals("vouchers_left_centavos", 50_000);
    app.get("/reports/money/export?from=2027-01-01&to=2027-01-31")
        .acting_as(&shop.marco)
        .await
        .assert_ok()
        .assert_see_text(&used.reference)
        .assert_see_text("\"0.00\",\"1000.00\"")
        .assert_dont_see_text(&shop.booking.reference);

    Ok(())
}
