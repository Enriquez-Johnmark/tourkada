//! W13.7: payment receipts, whose name goes on an invoice, and the numbers of the invoices that the company made.

use app::actions::{self, guest_details};
use app::http::handlers::public::my_receipts::{LineKind, lines};
use app::mail::{GuestMail, StaffAlert};
use app::models::{
    AuditLog, Booking, Company, Departure, DepartureStatus, Discount, DiscountKind, Extra, ExtraPer, Guest, Invoice,
    Payment, PaymentKind, User,
};
use app::rules::tax_number;
use app::tenancy;
use app::testing::{red_carabao, with_tax_details};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use laravel::{mail, storage};
use serde_json::Value;

/// Every test starts on 10 January 2027 at 9:00 in the Philippines, at a company that keeps its invoices since
/// 1 December. Ana's trip was on 8 January. She paid ₱2,500 for it, and has no invoice yet.
struct Office {
    company: Company,
    booking: Booking,
    ana: Guest,
    marco: User,
    admin: User,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-10T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        contact_email: "office@example.com"
    })
    .await?;
    with_tax_details(&mut company).await?;
    let (booking, ana) = book(date(2027, 1, 8), "Ana").await?;
    create!(Payment::factory().accepted() {
        booking: &booking,
        amount_centavos: 250_000,
        paid_on: date(2027, 1, 2),
        reference: "9012 345",
    })
    .await?;

    Ok(Office {
        company,
        booking,
        ana,
        marco: User::factory().create().await?,
        admin: User::factory().admin().create().await?,
    })
}

/// One confirmed guest on a trip of this day.
async fn book(day: Date, name: &str) -> laravel::Result<(Booking, Guest)> {
    let departure = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        departs_on: day,
        decision_on: day,
        min_pax: 1,
    })
    .await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    let guest = create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: name,
        last_name: "Reyes",
        email: format!("{}@example.com", name.to_lowercase()),
        price_centavos: 250_000,
    })
    .await?;

    Ok((booking, guest))
}

fn buyer(changes: Value) -> Value {
    let mut buyer =
        json!({ "name": "Acme Philippines Inc.", "address": "5 Ayala Avenue, Makati", "tax_number": "987654321" });
    buyer
        .as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());

    json!({ "buyer": buyer })
}

impl Office {
    async fn add(&self, app: &Application, booking: &Booking, number: &str) -> TestResponse {
        app.post(format!("/bookings/{}/invoices", booking.id))
            .json(json!({ "number": number, "issued_on": "2027-01-09", "amount_centavos": 250_000 }))
            .acting_as(&self.marco)
            .await
    }

    /// The references on the list of bookings that still need an invoice.
    async fn missing(&self, app: &Application) -> Vec<String> {
        let page = app.get("/invoices").acting_as(&self.marco).await;
        let page = page.assert_inertia();
        let rows = page
            .prop("bookings.data")
            .and_then(Value::as_array)
            .expect("a list")
            .clone();
        assert_eq!(page.prop("waiting"), Some(&json!(rows.len())));

        rows.iter()
            .map(|row| row["reference"].as_str().unwrap().to_owned())
            .collect()
    }

    async fn receipt_link(&self, booking: &Booking) -> laravel::Result<Option<String>> {
        let booking = loaded(booking).await?;

        actions::invoices::receipt_link(&booking).await
    }

    /// Open the booking as its guest, with the code from the email.
    async fn open(&self, app: &Application) -> TestResponse {
        let mail = mail::fake();
        let found = app
            .post("/my-booking")
            .form([("reference", self.booking.reference.as_str()), ("last_name", "Reyes")])
            .await;
        app.post("/my-booking/code").with_cookies_from(&found).await;
        let code = mail.queued::<app::mail::OneTimeCode>()[0].mailable().code.clone();

        app.put("/my-booking/code")
            .with_cookies_from(&found)
            .form([("code", code)])
            .await
    }
}

async fn loaded(booking: &Booking) -> laravel::Result<Booking> {
    Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::invoices,
            Booking::departure.with(Departure::tour_package),
        ))
        .find_or_fail(booking.id)
        .await
}

#[test]
fn a_tin_is_written_as_the_bir_writes_it() {
    for (typed, kept) in [
        ("123456789", "123-456-789-00000"),
        (" 123-456-789-000 ", "123-456-789-00000"),
        ("123 456 789 0012", "123-456-789-00012"),
        ("123.456.789.12345", "123-456-789-12345"),
    ] {
        assert_eq!(tax_number(typed).as_deref(), Some(kept));
    }

    for wrong in ["", "12345678", "1234567890", "123-456-78A", "123456789123456"] {
        assert_eq!(tax_number(wrong), None, "{wrong}");
    }
}

#[laravel::test]
async fn an_admin_fills_in_the_tax_details(app: Application) -> laravel::Result<()> {
    let company = red_carabao().await?;
    app.travel_to("2027-01-10T01:00:00Z".parse::<Timestamp>()?);
    let admin = User::factory().admin().create().await?;
    let send = async |form: Value| app.put("/settings/tax").json(form).acting_as(&admin).await;

    send(json!({ "tax_number": "12", "gives_receipts": true }))
        .await
        .assert_invalid(&["tax_name", "tax_number", "tax_address", "is_vat_registered"]);
    let details = json!({
        "tax_name": "Red Carabao Travel and Tours",
        "tax_number": "123456789000",
        "tax_address": "12 Rizal Street",
        "is_vat_registered": false,
        "gives_receipts": true,
        "keeps_invoices": true,
    });
    send(details.clone()).await.assert_redirect_to("/settings/tax");
    app.travel_to("2027-02-10T01:00:00Z".parse::<Timestamp>()?);
    send(details.clone()).await.assert_redirect_to("/settings/tax");
    app.get("/settings/tax")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("settings/Tax")
        .equals("details.tax_number", "123-456-789-00000")
        .equals("details.is_vat_registered", false)
        // The day it was turned on, and not the day it was last saved...
        .equals("invoices_since", "2027-01-10");
    app.get("/invoices").acting_as(&admin).await.assert_ok();

    let mut off = details;
    off["gives_receipts"] = json!(false);
    off["keeps_invoices"] = json!(false);
    send(off).await.assert_redirect_to("/settings/tax");
    let company = Company::find_or_fail(company.id).await?;
    assert_eq!((company.gives_receipts, company.invoices_since), (false, None));

    Ok(())
}

#[laravel::test]
async fn a_company_that_uses_none_of_it_sees_none_of_it(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let link = office.receipt_link(&office.booking).await?.expect("a receipt");
    let mut company = office.company.clone();
    update!(company {
        gives_receipts: false,
        invoices_since: None::<Date>
    })
    .await?;

    assert_eq!(office.receipt_link(&office.booking).await?, None);
    app.get(link).await.assert_not_found();
    app.get("/invoices").acting_as(&office.marco).await.assert_not_found();
    app.get("/invoices/export")
        .acting_as(&office.marco)
        .await
        .assert_not_found();
    office.add(&app, &office.booking, "0001").await.assert_not_found();
    app.get(format!("/bookings/{}", office.booking.id))
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals("invoice", Value::Null)
        .equals("receipt_url", Value::Null)
        .equals("auth.invoices_waiting", Value::Null);
    let opened = office.open(&app).await;
    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("details.invoice", Value::Null)
        .equals("details.receipt_url", Value::Null);
    app.put("/my-booking/invoice-details")
        .with_cookies_from(&opened)
        .json(buyer(json!({})))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_receipt_shows_what_was_booked_and_paid(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let link = office.receipt_link(&office.booking).await?.expect("a receipt");
    create!(Payment::factory().accepted() {
        booking: &office.booking,
        kind: PaymentKind::Refund,
        way: "Cash",
        amount_centavos: 50_000,
        paid_on: date(2027, 1, 9),
    })
    .await?;
    // Nobody checked this one yet, so it isn't on the receipt...
    create!(Payment::factory() { booking: &office.booking, amount_centavos: 11_100 }).await?;
    office.add(&app, &office.booking, "0042").await.assert_valid(&[]);

    app.get(&link)
        .await
        .assert_inertia()
        .component("public/Receipt")
        .equals("seller.name", "Red Carabao Travel and Tours")
        .equals("seller.tax_number", "123-456-789-00000")
        .equals("seller.is_vat_registered", true)
        .equals("reference", office.booking.reference.as_str())
        .equals("guest", "Ana Reyes")
        .equals("buyer", Value::Null)
        .has_count("lines", 1)
        .equals("lines.0.amount_centavos", 250_000)
        .has_count("payments", 2)
        .equals("payments.0.amount_centavos", 250_000)
        .equals("payments.0.is_refund", false)
        .equals("payments.1.is_refund", true)
        .equals("money.paid_centavos", 200_000)
        .equals("money.left_centavos", 50_000)
        .equals("invoices", json!(["0042"]));

    // The link is only for this booking...
    let (other, _) = book(date(2027, 1, 8), "Ben").await?;
    let changed = link.replace(
        &format!("/my-receipt/{}", office.booking.id),
        &format!("/my-receipt/{}", other.id),
    );
    app.get(changed).await.assert_forbidden();
    // ...and nobody paid anything for the other one.
    assert_eq!(office.receipt_link(&other).await?, None);

    Ok(())
}

#[laravel::test]
async fn the_lines_of_a_receipt_add_up_to_what_is_owed(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut booking = office.booking.clone();
    update!(booking {
        approved_discount: laravel::db::Json(Discount {
            kind: DiscountKind::Percent,
            amount: 10
        }),
    })
    .await?;
    let kayak = Extra {
        name: "Kayak".to_owned(),
        price_centavos: 30_000,
        per: ExtraPer::Guest,
    };
    let guest = async |name: &str| {
        create!(Guest::factory().confirmed() {
            booking: &booking,
            first_name: name,
            rate_name: "Child",
            price_centavos: 100_000,
        })
        .await
    };
    let mut ben = guest("Ben").await?;
    let mut carla = guest("Carla").await?;
    let mut dino = guest("Dino").await?;
    guest("Ella").await?;
    update!(ben {
        extras: laravel::db::Json(vec![kayak])
    })
    .await?;
    update!(carla {
        cancelled_at: laravel::now(),
        cancellation_reason: "Change of plans",
        cancellation_fee_centavos: 45_000
    })
    .await?;
    update!(dino {
        no_show_at: laravel::now()
    })
    .await?;
    // The database gives back a row that changed after the others...
    let mut ana = Guest::query()
        .filter(Guest::booking_id.eq(booking.id) & Guest::is_lead.eq(true))
        .first_or_fail()
        .await?;
    update!(ana {
        arrived_at: laravel::now()
    })
    .await?;

    let booking = loaded(&booking).await?;
    let lines = lines(&booking)?;
    let found: Vec<_> = lines
        .iter()
        .map(|line| (line.kind, line.name.as_deref(), line.count, line.amount_centavos))
        .collect();
    assert_eq!(
        found,
        [
            (LineKind::Guest, None, 1, 250_000),
            (LineKind::Guest, Some("Child"), 2, 200_000),
            (LineKind::Extra, Some("Kayak"), 1, 30_000),
            (LineKind::Discount, None, 1, -45_000),
            (LineKind::CancellationFee, None, 1, 45_000),
            (LineKind::NoShow, None, 1, 90_000),
        ]
    );
    let owed = actions::payments::Money::of(&booking)?.owed_centavos;
    assert_eq!(lines.iter().map(|line| line.amount_centavos).sum::<i64>(), owed);

    Ok(())
}

#[laravel::test]
async fn a_guest_says_whose_name_goes_on_the_invoice(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let opened = office.open(&app).await;
    let mail = mail::fake();
    let send = async |form: Value| {
        app.put("/my-booking/invoice-details")
            .with_cookies_from(&opened)
            .json(form)
            .await
    };

    send(buyer(json!({ "name": "", "address": "" })))
        .await
        .assert_invalid(&["buyer.name", "buyer.address"]);
    send(buyer(json!({}))).await.assert_redirect_to("/my-booking");
    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("details.invoice.can_ask", true)
        .equals("details.invoice.buyer.name", "Acme Philippines Inc.")
        .equals("details.invoice.buyer.tax_number", "987-654-321-00000");
    let alerts = mail.queued::<StaffAlert>();
    assert_eq!(alerts.len(), 1);
    assert!(!alerts[0].html().unwrap().contains("Acme"), "email can be forwarded");

    // It is on the receipt, and stays out of the history...
    app.get(office.receipt_link(&office.booking).await?.expect("a receipt"))
        .await
        .assert_inertia()
        .equals("buyer.name", "Acme Philippines Inc.");
    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.after, Some(json!({ "details_changed": ["invoice_details"] })));

    // A company abroad has another kind of number, or none...
    send(buyer(json!({ "tax_number": "DE 123456789" })))
        .await
        .assert_valid(&[]);
    let booking = Booking::find_or_fail(office.booking.id).await?;
    assert_eq!(
        booking.invoice_tax_number.as_deref().map(String::as_str),
        Some("DE 123456789")
    );
    send(buyer(json!({ "tax_number": null }))).await.assert_valid(&[]);

    // Once the invoice is written, only the office changes it...
    office.add(&app, &office.booking, "0042").await.assert_valid(&[]);
    send(buyer(json!({ "name": "Someone else" })))
        .await
        .assert_invalid(&["status"]);
    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("details.invoice.can_ask", false)
        .equals("details.invoice.lines.0.number", "0042");

    Ok(())
}

#[laravel::test]
async fn a_guest_and_the_office_take_the_name_off_again(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let url = format!("/bookings/{}/invoice-details", office.booking.id);
    let opened = office.open(&app).await;

    for by_guest in [true, false] {
        app.put(url.as_str())
            .json(buyer(json!({})))
            .acting_as(&office.marco)
            .await
            .assert_valid(&[]);
        assert!(Booking::find_or_fail(office.booking.id).await?.invoice_name.is_some());

        if by_guest {
            app.delete("/my-booking/invoice-details")
                .with_cookies_from(&opened)
                .await
                .assert_redirect_to("/my-booking");
        } else {
            app.delete(url.as_str()).acting_as(&office.marco).await;
        }

        let booking = Booking::find_or_fail(office.booking.id).await?;
        assert!(booking.invoice_name.is_none() && booking.invoice_asked_at.is_none());
    }

    Ok(())
}

#[laravel::test]
async fn the_number_of_an_invoice_belongs_to_one_booking(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let (other, _) = book(date(2027, 1, 7), "Ben").await?;
    let url = format!("/bookings/{}/invoices", office.booking.id);

    app.post(url.as_str())
        .json(json!({ "number": "SI-1", "issued_on": "2027-01-11", "amount_centavos": 0 }))
        .acting_as(&office.marco)
        .await
        .assert_invalid(&["amount_centavos"]);
    app.post(url.as_str())
        .json(json!({ "number": "SI-1", "issued_on": "2027-01-11", "amount_centavos": 100 }))
        .acting_as(&office.marco)
        .await
        .assert_invalid(&["issued_on"]);
    office.add(&app, &office.booking, "SI 0042").await.assert_valid(&[]);
    office.add(&app, &other, "si0042").await.assert_invalid_messages(&[(
        "number",
        format!(
            "Invoice SI 0042 is already on booking {}. Check the number.",
            office.booking.reference
        )
        .as_str(),
    )]);
    // A second invoice for guests who came later...
    office.add(&app, &office.booking, "SI 0043").await.assert_valid(&[]);
    assert_eq!(Invoice::query().count().await?, 2);

    // Someone typed it wrong...
    let invoice = Invoice::query()
        .filter(Invoice::number.eq("SI 0042"))
        .first_or_fail()
        .await?;
    app.delete(format!("/invoices/{}", invoice.id))
        .acting_as(&office.marco)
        .await;
    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(
        entry.before.as_ref().map(|before| &before["number"]),
        Some(&json!("SI 0042"))
    );
    office.add(&app, &other, "si0042").await.assert_valid(&[]);

    Ok(())
}

#[laravel::test]
async fn the_list_has_the_bookings_that_still_need_an_invoice(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    // Before the company turned this on, and after today...
    book(date(2026, 11, 30), "Old").await?;
    let (coming, _) = book(date(2027, 2, 1), "Coming").await?;
    // Cancelled for free, and with a fee...
    let (_, mut free) = book(date(2027, 1, 7), "Free").await?;
    update!(free {
        cancelled_at: laravel::now(),
        cancellation_reason: "Change of plans",
        cancellation_fee_centavos: 0
    })
    .await?;
    let (kept, mut late) = book(date(2027, 2, 2), "Late").await?;
    update!(late {
        cancelled_at: laravel::now(),
        cancellation_reason: "Change of plans",
        cancellation_fee_centavos: 125_000
    })
    .await?;
    // The company called this one off, and the guest hasn't answered yet...
    let (stopped, _) = book(date(2027, 1, 6), "Storm").await?;
    let mut departure = Departure::find_or_fail(stopped.departure_id).await?;
    update!(departure {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Storm",
    })
    .await?;
    // Someone who came along for free...
    let (_, mut child) = book(date(2027, 1, 6), "Child").await?;
    update!(child { price_centavos: 0 }).await?;
    // Never confirmed...
    let (_, mut held) = book(date(2027, 1, 5), "Held").await?;
    update!(held {
        confirmed_at: None::<Timestamp>
    })
    .await?;

    assert_eq!(
        office.missing(&app).await,
        [office.booking.reference.as_str(), kept.reference.as_str()]
    );
    app.get("/portal")
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals("waiting.invoices", 2)
        .equals("auth.invoices_waiting", 2);

    // Whoever asked comes first, also before the trip...
    app.put(format!("/bookings/{}/invoice-details", coming.id))
        .json(buyer(json!({})))
        .acting_as(&office.marco)
        .await
        .assert_valid(&[]);
    assert_eq!(
        office.missing(&app).await,
        [
            coming.reference.as_str(),
            office.booking.reference.as_str(),
            kept.reference.as_str()
        ]
    );

    // An invoice takes a booking off the list, and so does a reason...
    office.add(&app, &coming, "0001").await.assert_valid(&[]);
    let exemption = format!("/bookings/{}/invoice-exemption", kept.id);
    app.post(exemption.as_str())
        .json(json!({ "reason": "On the invoice of the agency" }))
        .acting_as(&office.marco)
        .await
        .assert_valid(&[]);
    assert_eq!(office.missing(&app).await, [office.booking.reference.as_str()]);
    app.delete(exemption.as_str()).acting_as(&office.marco).await;
    assert_eq!(
        office.missing(&app).await,
        [office.booking.reference.as_str(), kept.reference.as_str()]
    );
    app.post(exemption.as_str())
        .json(json!({ "reason": "On the invoice of the agency" }))
        .acting_as(&office.marco)
        .await
        .assert_valid(&[]);
    app.put(format!("/bookings/{}/invoice-details", kept.id))
        .json(buyer(json!({})))
        .acting_as(&office.marco)
        .await
        .assert_valid(&[]);
    assert_eq!(
        office.missing(&app).await,
        [kept.reference.as_str(), office.booking.reference.as_str()],
        "someone wants it after all"
    );
    app.post(format!("/bookings/{}/invoice-exemption", coming.id))
        .json(json!({ "reason": "No" }))
        .acting_as(&office.marco)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn the_invoices_of_a_period_download_for_the_bookkeeper(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    app.put(format!("/bookings/{}/invoice-details", office.booking.id))
        .json(buyer(json!({ "name": "=Acme" })))
        .acting_as(&office.marco)
        .await
        .assert_valid(&[]);
    office.add(&app, &office.booking, "0042").await.assert_valid(&[]);
    let (other, _) = book(date(2027, 1, 7), "Ben").await?;
    office.add(&app, &other, "0043").await.assert_valid(&[]);
    create!(Invoice::factory() { booking: &other, number: "0001", number_key: "0001" }).await?;

    app.get("/invoices?show=written&from=2027-01-01&to=2027-01-31")
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals("count", 2)
        .equals("sum_centavos", 500_000)
        .has_count("invoices.data", 2)
        .equals("invoices.data.0.number", "0042")
        .equals("invoices.data.0.booking.billed_to", "=Acme")
        .equals("invoices.data.1.booking.lead_guest", "Ben Reyes");
    let file = app
        .get("/invoices/export?from=2027-01-01&to=2027-01-31")
        .acting_as(&office.marco)
        .await;
    file.assert_ok()
        .assert_download("invoices-2027-01-01-to-2027-01-31.csv");
    let text = file.text();
    let rows: Vec<&str> = text.lines().skip(1).collect();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].contains("\"0042\"") && rows[0].contains("\"'=Acme\"") && rows[0].contains("\"2500.00\""));
    assert!(rows[1].contains("\"Ben Reyes\""));

    Ok(())
}

#[laravel::test]
async fn the_details_on_an_invoice_go_with_the_guests_details(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let url = format!("/bookings/{}", office.booking.id);
    app.put(format!("{url}/invoice-details"))
        .json(buyer(json!({})))
        .acting_as(&office.marco)
        .await
        .assert_valid(&[]);
    app.post(format!("{url}/invoice-exemption"))
        .json(json!({ "reason": "Billed with Mr. Cruz" }))
        .acting_as(&office.marco)
        .await
        .assert_valid(&[]);
    let sheet = guest_details::sheet(&office.admin, "ana@example.com").await?;
    assert!(sheet.contains("Acme Philippines Inc.") && sheet.contains("987-654-321-00000"));

    guest_details::delete(&office.admin, "ana@example.com").await?;
    let booking = Booking::find_or_fail(office.booking.id).await?;
    assert!(
        booking.invoice_name.is_none() && booking.invoice_address.is_none() && booking.invoice_tax_number.is_none()
    );
    assert_eq!(booking.no_invoice_reason.as_deref(), Some(guest_details::DELETED));
    assert!(Guest::find_or_fail(office.ana.id).await?.email.is_none());

    Ok(())
}

#[laravel::test]
async fn the_email_about_a_payment_has_the_receipt(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mail = mail::fake();
    let pay = async |amount: i64| {
        app.post(format!("/bookings/{}/refunds", office.booking.id))
            .json(json!({ "way": "Cash", "amount_centavos": amount, "paid_on": "2027-01-10" }))
            .acting_as(&office.marco)
            .await
            .assert_valid(&[]);
    };
    pay(10_000).await;
    assert!(mail.sent::<GuestMail>()[0].html().unwrap().contains("/my-receipt/"));

    let mut company = tenancy::company().await?;
    update!(company { gives_receipts: false }).await?;
    pay(20_000).await;
    assert!(!mail.sent::<GuestMail>()[1].html().unwrap().contains("/my-receipt/"));

    Ok(())
}

#[laravel::test]
async fn the_site_shows_the_certificate_of_the_company(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let office = office(&app).await?;
    app.get("/registration").await.assert_not_found();
    app.get("/sitemap.xml").await.assert_dont_see("/registration");
    let send = async |name: &str| {
        app.post("/settings/tax/certificate")
            .attach("photo", Attachment::fake_image(name, 900, 1200))
            .acting_as(&office.admin)
            .await
            .assert_redirect_to("/settings/tax");
    };
    send("first.png").await;
    let first = tenancy::company().await?.bir_certificate.expect("a picture").files();
    send("second.png").await;
    disk.assert_missing(&format!("companies/{}/{}", office.company.id, first[0]))
        .await;

    app.get("/registration")
        .await
        .assert_inertia()
        .component("public/Registration")
        .equals("tax_name", "Red Carabao Travel and Tours")
        .equals("site.has.registration", true);
    app.get("/sitemap.xml").await.assert_see("/registration");

    app.delete("/settings/tax/certificate")
        .acting_as(&office.admin)
        .await
        .assert_redirect_to("/settings/tax");
    app.get("/registration").await.assert_not_found();

    Ok(())
}
