use app::models::{Booking, BookingSource, Departure, DepartureStatus, TourPackage, User};
use app::testing::{isla_verde, red_carabao};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

const PHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)";

async fn open(app: &Application, path: &str, browser: &str) {
    app.get(path).header("user-agent", browser).await.assert_ok();
}

/// A trip on 1 February 2027. Each test starts on 5 January, just after midnight in the Philippines.
async fn trip(app: &Application) -> laravel::Result<Departure> {
    red_carabao().await?;
    app.travel_to("2027-01-04T16:30:00Z".parse::<Timestamp>()?);
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
    })
    .await?;

    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: &package,
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
    })
    .await
}

#[laravel::test]
async fn the_office_sees_how_many_look_start_and_book(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let manager = User::factory().create().await?;

    for _ in 0..3 {
        open(&app, "/tours/bohol-day-tour", PHONE).await;
    }

    open(&app, &format!("/book/{}", trip.id), PHONE).await;
    create!(Booking::factory() { departure: &trip, source: BookingSource::Website }).await?;
    create!(Booking::factory() { departure: &trip, source: BookingSource::Phone }).await?;

    app.get("/reports?from=2027-01-05&to=2027-01-05")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals(
            "visits",
            json!([{ "title": "Bohol Day Tour", "opened": 3, "started": 1, "booked": 1 }]),
        );
    app.get("/reports?from=2027-01-01&to=2027-01-04")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("visits", 0);

    // Nothing else is written down about them...
    let columns = db::query!(
        "SELECT string_agg(column_name, ' ' ORDER BY ordinal_position) FROM information_schema.columns
         WHERE table_name = 'visits'"
    )
    .scalar::<String>()
    .await?;
    assert_eq!(
        columns.as_deref(),
        Some("id company_id tour_package_id day opened started")
    );

    Ok(())
}

#[laravel::test]
async fn programs_staff_and_private_trips_are_not_counted(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let manager = User::factory().create().await?;
    let private = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package_id: trip.tour_package_id,
        departs_on: date(2027, 2, 2),
        decision_on: date(2027, 1, 25),
        is_private: true,
        private_code: "FAMILY",
    })
    .await?;

    for browser in ["Googlebot/2.1", "facebookexternalhit/1.1", "WhatsApp/2.23", ""] {
        open(&app, "/tours/bohol-day-tour", browser).await;
    }

    app.get("/tours/bohol-day-tour")
        .header("user-agent", PHONE)
        .acting_as(&manager)
        .await
        .assert_ok();
    open(&app, &format!("/book/{}?private=FAMILY", private.id), PHONE).await;

    app.assert_database_count("visits", 0).await;

    Ok(())
}

#[laravel::test]
async fn each_company_counts_its_own_visitors(app: Application) -> laravel::Result<()> {
    trip(&app).await?;
    let manager = User::factory().create().await?;
    // The other company has one visit on 1 January...
    Box::pin(isla_verde("ana@example.com")).await?;

    app.get("/reports?from=2027-01-01&to=2027-01-31")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("visits", 0);

    Ok(())
}
