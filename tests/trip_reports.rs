use app::actions::trip_reports;
use app::mail::StaffAlert;
use app::models::{AuditAction, AuditLog, Departure, DepartureStatus, TripReport, TripReportKind, User};
use app::testing::red_carabao;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};
use laravel::{mail, storage};

struct Trip {
    manager: User,
    guide: User,
    departure: Departure,
}

/// A trip on 1 February 2027. Each test starts at noon that day.
async fn trip(app: &Application) -> laravel::Result<Trip> {
    red_carabao().await?;
    app.travel_to("2027-02-01T04:00:00Z".parse::<Timestamp>()?);
    let guide = create!(User::factory().field_staff() { name: "Fe" }).await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
    })
    .await?;
    departure.staff().attach(&guide).await?;

    Ok(Trip {
        manager: create!(User::factory() { email: "manager@example.com" }).await?,
        guide,
        departure,
    })
}

impl Trip {
    fn path(&self) -> String {
        format!("/departures/{}/reports", self.departure.id)
    }

    async fn report(&self, app: &Application, user: &User, kind: &str, body: &str) -> TestResponse {
        app.post(self.path())
            .form([("kind", kind), ("body", body)])
            .acting_as(user)
            .await
    }
}

async fn only_report() -> laravel::Result<TripReport> {
    TripReport::query().sole().await
}

#[laravel::test]
async fn an_incident_reaches_every_manager_at_once(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    create!(User::factory().admin() { email: "ana@example.com" }).await?;
    create!(User::factory() { email: "gone@example.com", suspended_at: laravel::now() }).await?;
    let mail = mail::fake();

    trip.report(&app, &trip.guide, "incident", "A guest cut a foot on the reef.")
        .await
        .assert_redirect_to(trip.path());

    for address in ["manager@example.com", "ana@example.com"] {
        mail.assert_queued_to::<StaffAlert>(address);
    }
    mail.assert_queued_times::<StaffAlert>(2);

    // The words can be about someone's health, so the database can't read them, and the history leaves them out...
    let entry = AuditLog::query().sole().await?;
    assert_eq!(entry.action, AuditAction::TripReported);
    assert!(!serde_json::to_string(&entry)?.contains("reef"));
    app.assert_database_missing("trip_reports", json!({ "body": "A guest cut a foot on the reef." }))
        .await;

    app.get("/portal")
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .has_count("waiting.incidents", 1);
    app.post(format!("/trip-reports/{}/resolution", only_report().await?.id))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    app.get("/portal")
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .has_count("waiting.incidents", 0);
    app.get(trip.path())
        .acting_as(&trip.guide)
        .await
        .assert_inertia()
        .equals("reports.0.body", "A guest cut a foot on the reef.")
        .equals("reports.0.resolved_by", trip.manager.name.as_str());

    Ok(())
}

#[laravel::test]
async fn a_lost_cap_emails_nobody(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mail = mail::fake();

    trip.report(&app, &trip.guide, "item", "A blue cap is in the van.")
        .await
        .assert_redirect_to(trip.path());

    assert_eq!(only_report().await?.author_name, "Fe");
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn only_the_guides_of_a_trip_and_the_office_read_its_reports(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let other = User::factory().field_staff().create().await?;
    let agent = User::factory().agent().create().await?;
    let _disk = storage::fake("local")?;

    app.post(trip.path())
        .attach("photo", Attachment::fake_image("railing.png", 900, 600))
        .form([("kind", "incident"), ("body", "The boat's railing broke.")])
        .acting_as(&trip.guide)
        .await
        .assert_redirect_to(trip.path());
    let report = only_report().await?;
    let photo = format!("/trip-reports/{}/photo", report.id);

    for user in [&other, &agent] {
        app.get(trip.path()).acting_as(user).await.assert_forbidden();
        app.get(&photo).acting_as(user).await.assert_forbidden();
        trip.report(&app, user, "other", "Hello").await.assert_forbidden();
    }

    for user in [&trip.guide, &trip.manager] {
        app.get(&photo).acting_as(user).await.assert_ok();
    }

    // What a guide wrote is not theirs to remove...
    app.delete(format!("/trip-reports/{}", report.id))
        .acting_as(&trip.guide)
        .await
        .assert_forbidden();
    app.delete(format!("/trip-reports/{}", report.id))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    assert_eq!(TripReport::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn nothing_is_reported_before_the_day_of_the_trip(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    app.travel_to("2027-01-31T04:00:00Z".parse::<Timestamp>()?);

    trip.report(&app, &trip.guide, "other", "Early")
        .await
        .assert_invalid(&["status"]);

    app.travel(1.day());
    let mut departure = trip.departure.clone();
    update!(departure {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Storm"
    })
    .await?;
    trip.report(&app, &trip.manager, "other", "Late")
        .await
        .assert_invalid(&["status"]);

    assert_eq!(TripReport::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn old_reports_go_with_the_details_of_the_guests(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip_reports::add(
        &trip.guide,
        trip.departure.id,
        TripReportKind::Other,
        "Low tide.".to_owned(),
        None,
    )
    .await?;

    trip_reports::delete_before(date(2027, 2, 1)).await?;
    assert_eq!(TripReport::query().count().await?, 1);

    trip_reports::delete_before(date(2027, 2, 2)).await?;
    assert_eq!(TripReport::query().count().await?, 0);

    Ok(())
}
