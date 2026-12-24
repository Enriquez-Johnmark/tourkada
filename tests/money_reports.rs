use app::models::{Booking, Departure, DepartureStatus, Guest, Payment, PaymentKind, TourPackage, User};
use app::testing::{isla_verde, red_carabao};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

/// A booking of one guest for 2,500 pesos on a trip on this day.
async fn book(title: &str, departs_on: Date, status: DepartureStatus) -> laravel::Result<Booking> {
    let package = create!(TourPackage::factory().published() { title: title }).await?;
    let departure = create!(Departure::factory().status(status) {
        tour_package: &package,
        departs_on: departs_on,
        decision_on: departs_on,
    })
    .await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    create!(Guest::factory().lead().confirmed() { booking: &booking, first_name: "Jose", last_name: "Santos" }).await?;

    Ok(booking)
}

async fn pay(booking: &Booking, way: &str, amount_centavos: i64, day: Date) -> laravel::Result<Payment> {
    create!(Payment::factory().accepted() {
        booking: booking,
        way: way,
        amount_centavos: amount_centavos,
        paid_on: day,
        reference: "=1+1",
    })
    .await
}

#[laravel::test]
async fn the_money_of_a_period_adds_up(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let manager = User::factory().create().await?;
    app.travel_to("2027-02-10T01:00:00Z".parse::<Timestamp>()?);

    let bohol = book("Bohol Day Tour", date(2027, 2, 20), DepartureStatus::Scheduled).await?;
    let cebu = book("Cebu Day Tour", date(2027, 2, 15), DepartureStatus::Confirmed).await?;
    let past = book("Old Tour", date(2027, 2, 9), DepartureStatus::Completed).await?;
    let stormy = book("Stormy Tour", date(2027, 2, 21), DepartureStatus::Cancelled).await?;
    pay(&bohol, "GCash", 100_000, date(2027, 2, 1)).await?;
    pay(&bohol, "Cash", 50_000, date(2027, 2, 28)).await?;
    pay(&cebu, "GCash", 30_000, date(2027, 2, 3)).await?;
    pay(&stormy, "GCash", 20_000, date(2027, 1, 31)).await?;
    create!(Payment::factory().accepted() {
        booking: &past,
        kind: PaymentKind::Refund,
        way: "GCash",
        amount_centavos: 10_000,
        paid_on: date(2027, 2, 9),
    })
    .await?;
    // Nobody saw this money yet...
    create!(Payment::factory() { booking: &cebu, amount_centavos: 999, paid_on: date(2027, 2, 5) }).await?;

    app.get("/reports/money")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("sums.received_centavos", 180_000)
        .equals("sums.returned_centavos", 10_000)
        .equals("days", 28)
        .equals("before.received_centavos", 20_000)
        .equals("ways.0.name", "GCash")
        .equals("ways.0.received_centavos", 130_000)
        .equals("ways.0.returned_centavos", 10_000)
        .equals("ways.0.payments", 3)
        .equals("ways.1.name", "Cash")
        .equals("packages.0.name", "Bohol Day Tour")
        .equals("packages.0.received_centavos", 150_000)
        .has_count("packages", 3)
        // The trip that leaves first comes first, and trips that are over or called off are left out...
        .equals("owing.0.reference", cebu.reference.as_str())
        .equals("owing.0.left_centavos", 220_000)
        .equals("owing.1.left_centavos", 100_000)
        .equals("owing_count", 2)
        .equals("left_centavos", 320_000);

    app.get("/reports/money/export?from=2027-02-01&to=2027-02-28")
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_see_text(&format!(
            "\"2027-02-01\",\"{}\",\"Bohol Day Tour\",\"2027-02-20\",\"GCash\",\"'=1+1\",\"1000.00\",\"0.00\",\"The guest\"",
            bohol.reference
        ))
        .assert_see_text("\"0.00\",\"100.00\"")
        .assert_dont_see("Santos");

    Ok(())
}

#[laravel::test]
async fn a_company_never_sees_another_companys_money(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let other = isla_verde("someone@example.com").await?;
    let day = other.payment.paid_on;

    for path in ["/reports/money", "/reports/money/export"] {
        app.get(format!("{path}?from={day}&to={day}"))
            .acting_as(&manager)
            .await
            .assert_ok()
            .assert_dont_see(&other.booking.reference);
    }

    app.get(format!("/reports/money?from={day}&to={day}"))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("ways", 0)
        .equals("owing_count", 0);

    Ok(())
}
