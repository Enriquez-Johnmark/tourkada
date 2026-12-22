use app::models::{AuditAction, AuditLog, Booking, Departure, DepartureStatus, Guest, TourPackage, User};
use app::testing::red_carabao;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

/// A departure with a confirmed couple, a held guest, one whose hold ran out and one who cancelled.
async fn full_house() -> laravel::Result<(User, Departure)> {
    red_carabao().await?;
    let package = create!(TourPackage::factory().published() { slug: "bohol-day-tour" }).await?;
    let trip = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: &package,
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 2, 1),
    })
    .await?;
    let couple = create!(Booking::factory() { departure: &trip, emergency_contact_name: "Lola Nena" }).await?;
    create!(Guest::factory().confirmed() { booking: &couple, first_name: "Ben", last_name: "Reyes" }).await?;
    create!(Guest::factory().lead().confirmed() { booking: &couple, first_name: "Ana", last_name: "Reyes" }).await?;

    let other = create!(Booking::factory() { departure: &trip }).await?;
    create!(Guest::factory().lead() { booking: &other, first_name: "Held", last_name: "Guest" }).await?;
    create!(Guest::factory().expired() { booking: &other, first_name: "Late", last_name: "Guest" }).await?;
    create!(Guest::factory().cancelled() { booking: &other, first_name: "Gone", last_name: "Guest" }).await?;

    Ok((User::factory().create().await?, trip))
}

#[laravel::test]
async fn the_guest_list_shows_who_is_coming(app: Application) -> laravel::Result<()> {
    let (manager, trip) = full_house().await?;

    app.get(format!("/departures/{}/guests", trip.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("departures/Guests")
        .has_count("bookings", 1)
        .equals("bookings.0.emergency_contact_name", "Lola Nena")
        .has_count("bookings.0.guests", 2)
        .equals("bookings.0.guests.0.name", "Ana Reyes")
        .equals("bookings.0.guests.1.name", "Ben Reyes");

    app.get(format!("/departures/{}/guests?held=true", trip.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("bookings", 2)
        .has_count("bookings.1.guests", 1)
        .equals("bookings.1.guests.0.name", "Held Guest");

    // Looking at the list isn't an export...
    app.assert_database_count("audit_logs", 0).await;

    Ok(())
}

#[laravel::test]
async fn each_export_is_recorded_and_holds_no_formulas(app: Application) -> laravel::Result<()> {
    let (manager, trip) = full_house().await?;
    let booking = create!(Booking::factory() { departure: &trip }).await?;
    create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "=HYPERLINK(\"http://example.com\")",
        last_name: "Müller",
        contact_number: "+49 30 1234567",
    })
    .await?;

    let response = app
        .get(format!("/departures/{}/guests/export", trip.id))
        .acting_as(&manager)
        .await;
    response
        .assert_ok()
        .assert_download("guests-bohol-day-tour-2027-02-01.csv");
    let csv = response.text();

    assert_eq!(csv.lines().count(), 4);
    assert!(csv.contains(r#""'=HYPERLINK(""http://example.com"") Müller""#), "{csv}");
    assert!(csv.contains(r#""+49 30 1234567""#));
    assert!(!csv.contains("Held Guest"));

    let entry = AuditLog::query().first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::GuestListExported);
    assert_eq!(entry.actor_id, Some(manager.id));
    assert_eq!(entry.after.unwrap()["guests"], 3);

    Ok(())
}
