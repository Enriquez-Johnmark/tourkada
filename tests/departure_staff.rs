use app::models::{AuditLog, Departure, DepartureStatus, ItineraryDay, TourPackage, User};
use app::testing::{isla_verde, red_carabao};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines.
async fn manager(app: &Application) -> laravel::Result<User> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    create!(User::factory() { name: "Marco" }).await
}

async fn guide(name: &str) -> laravel::Result<User> {
    create!(User::factory().field_staff() { name: name }).await
}

async fn departure(package: &TourPackage, day: Date, time: &str) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: package,
        departs_on: day,
        departure_time: time,
        decision_on: day,
    })
    .await
}

async fn assign(app: &Application, manager: &User, departure: &Departure, staff: &[u64]) -> TestResponse {
    app.put(format!("/departures/{}/staff", departure.id))
        .json(json!({ "user_ids": staff }))
        .acting_as(manager)
        .await
}

async fn staff_of(departure: &Departure) -> laravel::Result<Vec<String>> {
    let staff = departure.staff().query().order_by(User::name.asc()).get().await?;

    Ok(staff.into_iter().map(|user| user.name).collect())
}

#[laravel::test]
async fn a_manager_chooses_who_runs_a_departure(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let (gina, felix) = (guide("Gina").await?, guide("Felix").await?);
    let trip = departure(
        &TourPackage::factory().published().create().await?,
        date(2027, 2, 1),
        "08:00",
    )
    .await?;

    assign(&app, &manager, &trip, &[gina.id, felix.id])
        .await
        .assert_redirect();
    assert_eq!(staff_of(&trip).await?, ["Felix", "Gina"]);

    assign(&app, &manager, &trip, &[gina.id]).await.assert_redirect();
    assert_eq!(staff_of(&trip).await?, ["Gina"]);

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.before, Some(json!({ "staff": ["Felix", "Gina"] })));
    assert_eq!(entry.after, Some(json!({ "staff": ["Gina"] })));

    Ok(())
}

#[laravel::test]
async fn suspended_and_other_companies_staff_cannot_be_chosen(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let gina = guide("Gina").await?;
    let suspended = User::factory().field_staff().suspended().create().await?;
    let stranger = isla_verde("isla-verde@example.com").await?.admin;
    let trip = departure(
        &TourPackage::factory().published().create().await?,
        date(2027, 2, 1),
        "08:00",
    )
    .await?;

    for id in [suspended.id, stranger.id] {
        assign(&app, &manager, &trip, &[gina.id, id])
            .await
            .assert_invalid(&["user_ids"]);
    }

    assert!(staff_of(&trip).await?.is_empty());

    app.get(format!("/departures/{}/edit", trip.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("staff", 2)
        .equals("staff.0.name", "Gina")
        .equals("staff.1.name", "Marco");

    Ok(())
}

#[laravel::test]
async fn the_page_warns_when_someone_already_runs_a_trip_on_those_days(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let gina = guide("Gina").await?;
    let day = |title: &str| ItineraryDay {
        title: title.into(),
        description: None,
        ..ItineraryDay::default()
    };
    let three_days = create!(TourPackage::factory().published() {
        title: "Island hopping",
        itinerary: vec![day("One"), day("Two"), day("Three")],
    })
    .await?;
    let one_day = TourPackage::factory().published().create().await?;

    // Island hopping runs from the 1st to the 3rd...
    let long = departure(&three_days, date(2027, 2, 1), "08:00").await?;
    let island_hopping = long.id;
    let cancelled = create!(Departure::factory().status(DepartureStatus::Cancelled) {
        tour_package: &one_day,
        departs_on: date(2027, 2, 3),
        decision_on: date(2027, 2, 3),
    })
    .await?;
    long.staff().attach(&gina).await?;
    cancelled.staff().attach(&gina).await?;

    for (trip, warnings) in [
        (departure(&one_day, date(2027, 2, 3), "14:00").await?, 1),
        (departure(&one_day, date(2027, 2, 4), "08:00").await?, 0),
        (departure(&three_days, date(2027, 1, 29), "08:00").await?, 0),
        (departure(&three_days, date(2027, 1, 30), "08:00").await?, 1),
        // A trip doesn't clash with itself...
        (long, 0),
    ] {
        app.get(format!("/departures/{}/edit", trip.id))
            .acting_as(&manager)
            .await
            .assert_inertia()
            .equals("staff.0.name", "Gina")
            .has_count("staff.0.other_trips", warnings)
            .has_count("staff.1.other_trips", 0);

        // It is only a warning...
        assign(&app, &manager, &trip, &[gina.id]).await.assert_redirect();
        if trip.id != island_hopping {
            trip.staff().detach(&gina).await?;
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_staff_of_a_finished_departure_cannot_change(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let gina = guide("Gina").await?;

    for status in [DepartureStatus::Completed, DepartureStatus::Cancelled] {
        let trip = Departure::factory().status(status).create().await?;
        assign(&app, &manager, &trip, &[gina.id])
            .await
            .assert_invalid(&["user_ids"]);
    }

    Ok(())
}
