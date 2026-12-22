use app::jobs::CheckDepartures;
use app::mail::DeparturesAlert;
use app::models::{Booking, Departure, DepartureStatus, Guest, TourPackage, User};
use app::testing::red_carabao;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

#[laravel::test]
async fn managers_hear_once_about_a_trip_below_its_minimum(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    // 12:30 in the morning of 4 January in the Philippines, while it is still the 3rd in UTC...
    app.travel_to("2027-01-03T15:30:00Z".parse::<Timestamp>()?);
    let manager = create!(User::factory() { email: "marco@example.com" }).await?;
    create!(User::factory().suspended() { email: "gone@example.com" }).await?;
    create!(User::factory().field_staff() { email: "guide@example.com" }).await?;
    let mail = mail::fake();
    let package = create!(TourPackage::factory().published() { title: "Bohol Day Tour" }).await?;
    let trip = async |status, confirmed: usize| {
        let trip = create!(Departure::factory().status(status) {
            tour_package: &package,
            departs_on: date(2027, 1, 11),
            decision_on: date(2027, 1, 4),
            min_pax: 2,
        })
        .await?;
        let booking = create!(Booking::factory() { departure: &trip }).await?;
        create!(Guest::factory().lead() { booking: &booking }).await?;

        for _ in 0..confirmed {
            create!(Guest::factory().confirmed() { booking: &booking }).await?;
        }

        laravel::Result::<Departure>::Ok(trip)
    };
    let short = trip(DepartureStatus::Scheduled, 1).await?;
    trip(DepartureStatus::Scheduled, 2).await?;
    trip(DepartureStatus::Confirmed, 0).await?;

    app.job(CheckDepartures).await.assert_succeeded();
    mail.assert_nothing_sent();

    app.travel(1.hour());
    for _ in 0..2 {
        app.job(CheckDepartures).await.assert_succeeded();
    }

    let sent = mail.queued::<DeparturesAlert>();
    assert_eq!(sent.len(), 1, "one email to one Manager, once");
    assert!(sent[0].to().iter().any(|to| to.email() == "marco@example.com"));
    let html = sent[0].html().unwrap_or_default();
    assert_eq!(html.matches("1 of at least 2 guests confirmed").count(), 1);
    assert!(html.contains(&format!("/departures/{}/edit", short.id)));

    app.get("/departures")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("undecided", 1)
        .equals("undecided.0", short.id);
    app.get(format!("/departures/{}/edit", short.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("needs_decision", true);

    Ok(())
}
