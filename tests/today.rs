use app::models::{Booking, Departure, DepartureStatus, Guest, TourPackage, User};
use app::testing::red_carabao;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

async fn trip(package: &TourPackage, status: DepartureStatus, departs_on: Date) -> laravel::Result<Departure> {
    create!(Departure::factory().status(status) {
        tour_package: package,
        departs_on: departs_on,
        decision_on: departs_on.min(date(2027, 2, 1)),
        min_pax: 2,
    })
    .await
}

#[laravel::test]
async fn today_shows_the_trips_and_what_waits(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    app.travel_to("2027-02-01T00:30:00Z".parse::<Timestamp>()?);
    let manager = User::factory().create().await?;
    let package = create!(TourPackage::factory().published() { title: "Bohol Day Tour" }).await?;
    let now = trip(&package, DepartureStatus::Confirmed, date(2027, 2, 1)).await?;
    let soon = trip(&package, DepartureStatus::Scheduled, date(2027, 2, 5)).await?;
    let late = trip(&package, DepartureStatus::Confirmed, date(2027, 1, 20)).await?;
    trip(&package, DepartureStatus::Scheduled, date(2027, 3, 5)).await?;
    trip(&package, DepartureStatus::Completed, date(2027, 1, 19)).await?;
    let ana = create!(User::factory().field_staff() { name: "Ana" }).await?;
    now.staff().attach(&ana).await?;

    let booked = create!(Booking::factory() { departure: &now }).await?;
    create!(Guest::factory().lead().confirmed() { booking: &booked }).await?;
    let asked = create!(Booking::factory() { departure: &soon }).await?;
    create!(Guest::factory().lead() { booking: &asked }).await?;

    app.get("/portal")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Today")
        .has_count("now", 1)
        .equals("now.0.id", now.id)
        .equals("now.0.unmarked", 1)
        .equals("now.0.staff.0", "Ana")
        .has_count("coming", 1)
        .equals("coming.0.id", soon.id)
        .equals("coming.0.seats.held", 1)
        // Two are below their minimum on the day to decide, and one of those is a month away...
        .has_count("undecided", 2)
        .equals("undecided.0.id", soon.id)
        .has_count("unfinished", 1)
        .equals("unfinished.0.id", late.id)
        .equals("waiting.held", 1)
        .equals("waiting.requests", 0);

    // The number is the list it opens...
    app.get("/bookings?show=held")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("bookings.data", 1);

    Ok(())
}
