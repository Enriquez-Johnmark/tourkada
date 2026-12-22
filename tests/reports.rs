use app::actions::seats;
use app::models::{Booking, BookingSource, Departure, DepartureStatus, Guest, TourPackage, User};
use app::testing::{isla_verde, red_carabao};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

async fn trip(day: Date, status: DepartureStatus) -> laravel::Result<Departure> {
    let package = create!(TourPackage::factory().published() { title: "Bohol Day Tour" }).await?;

    create!(Departure::factory().status(status) {
        tour_package: &package,
        departs_on: day,
        decision_on: day,
        capacity: 10,
    })
    .await
}

/// A booking with two confirmed guests, a held one and one who cancelled.
async fn book(trip: &Departure, source: BookingSource) -> laravel::Result<Booking> {
    let booking = create!(Booking::factory() { departure: trip, source: source }).await?;
    Guest::factory()
        .confirmed()
        .for_(Guest::booking, &booking)
        .count(2)
        .create()
        .await?;
    create!(Guest::factory() { booking: &booking }).await?;
    create!(Guest::factory().confirmed().cancelled() { booking: &booking }).await?;

    Ok(booking)
}

#[laravel::test]
async fn the_totals_match_the_departures_and_bookings_they_come_from(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let manager = User::factory().create().await?;
    app.travel_to("2027-02-10T01:00:00Z".parse::<Timestamp>()?);

    let first = trip(date(2027, 2, 1), DepartureStatus::Completed).await?;
    let last = trip(date(2027, 2, 28), DepartureStatus::Scheduled).await?;
    let stormy = trip(date(2027, 2, 3), DepartureStatus::Cancelled).await?;
    book(&first, BookingSource::Phone).await?;
    book(&first, BookingSource::Phone).await?;
    book(&last, BookingSource::WalkIn).await?;
    book(&stormy, BookingSource::Email).await?;
    let mut absent = Guest::query().order_by(Guest::id.asc()).first_or_fail().await?;
    update!(absent {
        no_show_at: laravel::now()
    })
    .await?;

    // None of these belong to February's report...
    for (day, status) in [
        (date(2027, 1, 31), DepartureStatus::Completed),
        (date(2027, 3, 1), DepartureStatus::Scheduled),
        (date(2027, 2, 5), DepartureStatus::Draft),
    ] {
        book(&trip(day, status).await?, BookingSource::Website).await?;
    }

    let page = app.get("/reports").acting_as(&manager).await;
    let running = seats::taken(&[first.id, last.id]).await?;
    page.assert_inertia()
        .equals("from", "2027-02-01")
        .equals("to", "2027-02-28")
        .has_count("departures", 3)
        .equals("departures.0.id", first.id)
        .equals("departures.0.confirmed", running[&first.id].confirmed)
        .equals("departures.1.id", stormy.id)
        .equals(
            "totals",
            json!({
                "departures": 2,
                "called_off": 1,
                "capacity": 20,
                "confirmed": running.values().map(|taken| taken.confirmed).sum::<i64>(),
                "held": running.values().map(|taken| taken.held).sum::<i64>(),
                "cancelled": 3,
                "no_shows": 1,
            }),
        )
        .equals(
            "sources",
            json!([
                { "source": "phone", "bookings": 2, "guests": 4 },
                { "source": "walk_in", "bookings": 1, "guests": 2 },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn a_period_can_be_chosen_and_downloaded(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let spring = trip(date(2027, 3, 1), DepartureStatus::Completed).await?;
    book(&spring, BookingSource::Phone).await?;
    let mut package = TourPackage::find_or_fail(spring.tour_package_id).await?;
    update!(package {
        title: "=Bohol, \"best\""
    })
    .await?;

    let file = app
        .get("/reports/export?from=2027-03-01&to=2027-03-31")
        .acting_as(&manager)
        .await;
    file.assert_ok()
        .assert_see_text("\"2027-03-01\",\"'=Bohol, \"\"best\"\"\",\"completed\",\"10\",\"2\",\"1\",\"1\",\"0\",\"0\"");

    // Days in the wrong order or many years apart still give a page...
    for (query, to) in [
        ("from=2027-03-01&to=2027-01-01", "2027-03-01"),
        ("from=2027-03-01&to=2099-01-01", "2028-03-01"),
        ("from=9999-12-01&to=9999-12-31", "9999-12-31"),
    ] {
        app.get(format!("/reports?{query}"))
            .acting_as(&manager)
            .await
            .assert_inertia()
            .equals("to", to);
    }

    Ok(())
}

#[laravel::test]
async fn a_report_counts_only_the_companys_own_guests(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let other = isla_verde("someone@example.com").await?;
    let day = other.departure.departs_on;

    app.get(format!("/reports?from={day}&to={day}"))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("departures", 0)
        .has_count("sources", 0);

    Ok(())
}
