use app::models::{BlackoutDate, Booking, Departure, DepartureStatus, Guest, TourPackage, User};
use app::testing::red_carabao;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

async fn trip(package: &TourPackage, day: Date, status: DepartureStatus) -> laravel::Result<Departure> {
    create!(Departure::factory().status(status) { tour_package: package, departs_on: day, decision_on: day }).await
}

#[laravel::test]
async fn both_views_show_the_same_numbers(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().published().create().await?;
    let departure = trip(&package, date(2027, 1, 31), DepartureStatus::Scheduled).await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;

    for guest in [
        Guest::factory().lead().confirmed(),
        Guest::factory().confirmed(),
        Guest::factory(),
        Guest::factory().expired(),
        Guest::factory().cancelled(),
    ] {
        guest.for_(Guest::booking, &booking).create().await?;
    }

    for address in ["/departures", "/departures/calendar"] {
        let data = if address == "/departures" {
            "departures.data"
        } else {
            "departures"
        };
        let seats = format!("seats.{}", departure.id);

        app.get(address)
            .acting_as(&manager)
            .await
            .assert_inertia()
            .has_count(data, 1)
            .equals(&format!("{data}.0.capacity"), 12)
            .equals(&format!("{data}.0.min_pax"), 4)
            .equals(&format!("{seats}.confirmed"), 2)
            .equals(&format!("{seats}.held"), 1);
    }

    Ok(())
}

#[laravel::test]
async fn the_calendar_shows_one_month_of_trips_that_can_run(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    // Still 31 December in London, but 1 January in the Philippines...
    app.travel_to("2026-12-31T16:30:00Z".parse::<Timestamp>()?);
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().published().create().await?;
    let other = TourPackage::factory().published().create().await?;

    trip(&package, date(2026, 12, 31), DepartureStatus::Completed).await?;
    trip(&package, date(2027, 1, 5), DepartureStatus::Cancelled).await?;
    let first = trip(&package, date(2027, 1, 1), DepartureStatus::Draft).await?;
    let second = trip(&other, date(2027, 1, 31), DepartureStatus::Confirmed).await?;
    let next = trip(&package, date(2027, 2, 1), DepartureStatus::Scheduled).await?;
    create!(BlackoutDate::factory() { starts_on: date(2026, 12, 30), ends_on: date(2027, 1, 2) }).await?;
    let open = async |query: &str| {
        app.get(format!("/departures/calendar{query}"))
            .acting_as(&manager)
            .await
    };

    open("")
        .await
        .assert_inertia()
        .component("departures/Calendar")
        .equals("first", "2027-01-01")
        .equals("previous_month", "2026-12")
        .equals("next_month", "2027-02")
        .has_count("departures", 2)
        .equals("departures.0.id", first.id)
        .equals("departures.1.id", second.id)
        .has_count("blackouts", 1);

    open(&format!("?month=2027-01&package={}", other.id))
        .await
        .assert_inertia()
        .has_count("departures", 1)
        .equals("departures.0.id", second.id);

    open("?month=2027-02")
        .await
        .assert_inertia()
        .equals("departures.0.id", next.id)
        .has_count("blackouts", 0);

    // Nonsense in the address shows this month...
    open("?month=2027-13")
        .await
        .assert_inertia()
        .equals("first", "2027-01-01");

    app.get(format!("/departures?package={}", other.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("departures.data", 1)
        .equals("departures.data.0.id", second.id);

    Ok(())
}
