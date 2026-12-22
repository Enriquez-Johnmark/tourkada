use app::models::{
    AuditAction, AuditLog, BlackoutDate, Booking, Departure, DepartureSchedule, DepartureStatus, Guest, TourPackage,
    User,
};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

/// Monday, Wednesday and Friday for the first two weeks of February 2027, which starts on a Monday.
fn form(package: &TourPackage, changes: Value) -> Value {
    let mut form = json!({
        "tour_package_id": package.id,
        "weekdays": [1, 3, 5],
        "starts_on": "2027-02-01",
        "ends_on": "2027-02-14",
        "departure_time": "08:00",
        "min_pax": 4,
        "capacity": 12,
        "decision_days": 7,
    });

    for (field, value) in changes.as_object().unwrap() {
        form[field] = value.clone();
    }

    form
}

/// Every test starts on Friday 1 January 2027, at 9 in the morning in the Philippines.
async fn manager(app: &Application) -> laravel::Result<(User, TourPackage)> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    Ok((
        User::factory().create().await?,
        TourPackage::factory().published().create().await?,
    ))
}

async fn save(app: &Application, manager: &User, form: Value) -> laravel::Result<DepartureSchedule> {
    app.post("/schedules")
        .json(form)
        .acting_as(manager)
        .await
        .assert_redirect_contains("/schedules");

    DepartureSchedule::query()
        .order_by(DepartureSchedule::id.desc())
        .first_or_fail()
        .await
}

async fn change(app: &Application, manager: &User, schedule: &DepartureSchedule, form: Value) -> TestResponse {
    app.put(format!("/schedules/{}", schedule.id))
        .json(form)
        .acting_as(manager)
        .await
}

/// The day of the month and status of every departure, in order.
async fn departures() -> laravel::Result<Vec<(i8, DepartureStatus)>> {
    Ok(Departure::query()
        .order_by(Departure::departs_on.asc())
        .get()
        .await?
        .iter()
        .map(|departure| (departure.departs_on.day(), departure.status))
        .collect())
}

async fn days() -> laravel::Result<Vec<i8>> {
    Ok(departures().await?.into_iter().map(|(day, _)| day).collect())
}

async fn departure_on(day: i8) -> laravel::Result<Departure> {
    Departure::query()
        .filter(Departure::departs_on.eq(date(2027, 2, day)))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_schedule_creates_a_departure_on_each_of_its_days(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    save(&app, &manager, form(&package, json!({}))).await?;

    assert_eq!(days().await?, [1, 3, 5, 8, 10, 12]);

    let first = departure_on(1).await?;
    assert_eq!(first.status, DepartureStatus::Scheduled);
    assert_eq!(first.tour_package_id, package.id);
    assert_eq!(
        (first.departure_time.as_str(), first.min_pax, first.capacity),
        ("08:00", 4, 12)
    );
    assert_eq!(first.decision_on, date(2027, 1, 25));

    let entry = AuditLog::query().first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::ScheduleCreated);
    assert_eq!(entry.after.unwrap()["upcoming_departures"], 6);

    Ok(())
}

#[laravel::test]
async fn saving_a_schedule_again_never_creates_a_departure_twice(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    let schedule = save(&app, &manager, form(&package, json!({}))).await?;
    let before = Departure::query()
        .order_by(Departure::id.asc())
        .pluck(Departure::id)
        .await?;

    for _ in 0..2 {
        change(&app, &manager, &schedule, form(&package, json!({})))
            .await
            .assert_redirect();
    }

    let after = Departure::query()
        .order_by(Departure::id.asc())
        .pluck(Departure::id)
        .await?;
    assert_eq!(after, before);

    // The database refuses too, whatever the code does...
    let twin = create!(Departure::factory() {
        tour_package: &package,
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 2, 1),
        departure_schedule_id: schedule.id,
    })
    .await;
    assert!(twin.is_err());

    Ok(())
}

#[laravel::test]
async fn changing_a_schedule_leaves_decided_departures_alone(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    let schedule = save(&app, &manager, form(&package, json!({}))).await?;

    let mut confirmed = departure_on(1).await?;
    update!(confirmed {
        status: DepartureStatus::Confirmed
    })
    .await?;
    let mut cancelled = departure_on(8).await?;
    update!(cancelled {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Typhoon"
    })
    .await?;

    // From Monday, Wednesday and Friday to Monday and Tuesday, with a bigger boat...
    let changes = json!({ "weekdays": [1, 2], "capacity": 20, "departure_time": "09:30" });
    change(&app, &manager, &schedule, form(&package, changes))
        .await
        .assert_redirect();

    assert_eq!(
        departures().await?,
        [
            (1, DepartureStatus::Confirmed),
            (2, DepartureStatus::Scheduled),
            (8, DepartureStatus::Cancelled),
            (9, DepartureStatus::Scheduled),
        ]
    );
    assert_eq!(departure_on(1).await?.capacity, 12);
    assert_eq!(departure_on(2).await?.capacity, 20);
    assert_eq!(departure_on(2).await?.departure_time, "09:30");

    Ok(())
}

#[laravel::test]
async fn deleting_a_schedule_keeps_decided_departures(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    let schedule = save(&app, &manager, form(&package, json!({}))).await?;
    let mut confirmed = departure_on(1).await?;
    update!(confirmed {
        status: DepartureStatus::Confirmed
    })
    .await?;

    app.delete(format!("/schedules/{}", schedule.id))
        .acting_as(&manager)
        .await
        .assert_redirect();

    assert_eq!(departures().await?, [(1, DepartureStatus::Confirmed)]);
    assert_eq!(departure_on(1).await?.departure_schedule_id, None);
    assert_eq!(DepartureSchedule::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn past_days_are_never_touched(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    let schedule = save(&app, &manager, form(&package, json!({}))).await?;

    // Friday 5 February, an hour after that day's trip left...
    app.travel_to("2027-02-05T01:00:00Z".parse::<Timestamp>()?);
    change(&app, &manager, &schedule, form(&package, json!({ "weekdays": [2] })))
        .await
        .assert_redirect();

    assert_eq!(days().await?, [1, 3, 5, 9]);

    Ok(())
}

#[laravel::test]
async fn nothing_is_created_on_blackout_dates(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    create!(BlackoutDate::factory() {
        starts_on: date(2027, 2, 3),
        ends_on: date(2027, 2, 5),
        reason: "Island fiesta",
    })
    .await?;
    save(&app, &manager, form(&package, json!({}))).await?;
    assert_eq!(days().await?, [1, 8, 10, 12]);

    app.post("/departures")
        .json(json!({
            "tour_package_id": package.id,
            "departs_on": "2027-02-04",
            "departure_time": "08:00",
            "min_pax": 4,
            "capacity": 12,
            "decision_on": "2027-02-01",
        }))
        .acting_as(&manager)
        .await
        .assert_invalid(&["departs_on"]);

    // A draft made before the blackout can't be scheduled either...
    let draft = create!(Departure::factory() {
        tour_package: &package,
        departs_on: date(2027, 2, 4),
        decision_on: date(2027, 2, 1),
    })
    .await?;
    app.post(format!("/departures/{}/publication", draft.id))
        .json(json!({}))
        .acting_as(&manager)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn new_blackout_dates_warn_about_departures_already_on_them(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    save(&app, &manager, form(&package, json!({}))).await?;
    let mut cancelled = departure_on(5).await?;
    update!(cancelled {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Typhoon"
    })
    .await?;

    app.post("/blackout-dates")
        .json(json!({ "starts_on": "2027-02-01", "ends_on": "2027-02-05", "reason": "Island fiesta" }))
        .acting_as(&manager)
        .await
        .assert_redirect();

    // Nothing is cancelled by itself, and the cancelled trip on the 5th needs no attention...
    assert_eq!(days().await?, [1, 3, 5, 8, 10, 12]);
    app.get("/blackout-dates")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("blackouts", 1)
        .has_count("blackouts.0.departures", 2)
        .equals("blackouts.0.departures.0.departs_on", "2027-02-01");

    Ok(())
}

#[laravel::test]
async fn a_change_leaves_departures_with_bookings_alone(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    let schedule = save(&app, &manager, form(&package, json!({}))).await?;
    let booked = departure_on(3).await?;
    let booking = create!(Booking::factory() { departure: &booked }).await?;
    // Its only guest cancelled, but the booking still belongs to this departure...
    Guest::factory()
        .lead()
        .cancelled()
        .for_(Guest::booking, &booking)
        .create()
        .await?;

    change(
        &app,
        &manager,
        &schedule,
        form(&package, json!({ "weekdays": [1], "capacity": 20 })),
    )
    .await
    .assert_redirect();
    assert_eq!(days().await?, [1, 3, 8]);
    assert_eq!(departure_on(1).await?.capacity, 20);
    assert_eq!(departure_on(3).await?.capacity, 12);

    app.delete(format!("/schedules/{}", schedule.id))
        .acting_as(&manager)
        .await
        .assert_redirect();
    assert_eq!(days().await?, [3]);

    Ok(())
}

#[laravel::test]
async fn removing_blackout_dates_lets_schedules_fill_the_gap(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    let blackout = create!(BlackoutDate::factory() {
        starts_on: date(2027, 2, 1),
        ends_on: date(2027, 2, 7),
        reason: "Island fiesta",
    })
    .await?;
    save(&app, &manager, form(&package, json!({}))).await?;
    let mut cancelled = departure_on(12).await?;
    update!(cancelled {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Typhoon"
    })
    .await?;

    app.delete(format!("/blackout-dates/{}", blackout.id))
        .acting_as(&manager)
        .await
        .assert_redirect();

    // The cancelled trip on the 12th stays cancelled...
    assert_eq!(days().await?, [1, 3, 5, 8, 10, 12]);
    assert_eq!(departure_on(12).await?.status, DepartureStatus::Cancelled);

    Ok(())
}

#[laravel::test]
async fn a_schedule_that_makes_no_sense_is_refused(app: Application) -> laravel::Result<()> {
    let (manager, package) = manager(&app).await?;
    let draft = TourPackage::factory().create().await?;

    for (changes, field) in [
        (json!({ "weekdays": [] }), "weekdays"),
        (json!({ "weekdays": [0] }), "weekdays.0"),
        (json!({ "weekdays": [8] }), "weekdays.0"),
        (json!({ "ends_on": "2027-01-31" }), "ends_on"),
        (json!({ "ends_on": "2028-02-03" }), "ends_on"),
        // A Saturday and Sunday, so no Monday, Wednesday or Friday falls between them...
        (json!({ "starts_on": "2027-02-06", "ends_on": "2027-02-07" }), "ends_on"),
        // Every day has passed...
        (json!({ "starts_on": "2026-12-01", "ends_on": "2026-12-31" }), "ends_on"),
        (json!({ "capacity": 3 }), "capacity"),
        (json!({ "tour_package_id": draft.id }), "tour_package_id"),
    ] {
        app.post("/schedules")
            .json(form(&package, changes.clone()))
            .acting_as(&manager)
            .await
            .assert_invalid(&[field]);
    }

    assert_eq!(DepartureSchedule::query().count().await?, 0);
    assert_eq!(Departure::query().count().await?, 0);

    Ok(())
}
