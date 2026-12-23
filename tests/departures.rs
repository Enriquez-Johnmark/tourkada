use app::models::{AuditLog, Departure, DepartureStatus, PackageStatus, TourPackage, User};
use app::tenancy::{self, Tenant};
use app::testing::{isla_verde, red_carabao};
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

const ACTIONS: [&str; 4] = ["publication", "confirmation", "completion", "cancellation"];

fn form(package: &TourPackage, changes: Value) -> Value {
    let mut form = json!({
        "tour_package_id": package.id,
        "departs_on": "2027-06-15",
        "departure_time": "08:00",
        "min_pax": 4,
        "capacity": 12,
        "decision_on": "2027-06-08",
    });

    for (field, value) in changes.as_object().unwrap() {
        form[field] = value.clone();
    }

    form
}

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines.
async fn manager(app: &Application) -> laravel::Result<User> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    User::factory().create().await
}

async fn press(app: &Application, manager: &User, departure: &Departure, action: &str) -> TestResponse {
    app.post(format!("/departures/{}/{action}", departure.id))
        .json(json!({ "reason": "Typhoon" }))
        .acting_as(manager)
        .await
}

async fn status_of(departure: &Departure) -> laravel::Result<DepartureStatus> {
    Ok(Departure::find_or_fail(departure.id).await?.status)
}

#[laravel::test]
async fn a_manager_plans_a_departure_and_it_is_recorded(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let package = TourPackage::factory().create().await?;

    app.post("/departures")
        .json(form(&package, json!({})))
        .acting_as(&manager)
        .await
        .assert_redirect();

    let departure = Departure::query().first().await?.unwrap();
    assert_eq!(departure.status, DepartureStatus::Draft);
    assert_eq!(departure.departs_on, date(2027, 6, 15));
    assert_eq!(departure.decision_on, date(2027, 6, 8));
    assert_eq!((departure.min_pax, departure.capacity), (4, 12));

    app.put(format!("/departures/{}", departure.id))
        .json(form(&package, json!({ "capacity": 20 })))
        .acting_as(&manager)
        .await
        .assert_redirect();

    let history = AuditLog::query().order_by(AuditLog::id.asc()).get().await?;
    assert_eq!(
        history[0].subject_label.as_deref(),
        Some("Bohol Countryside Tour, Jun 15, 2027 08:00")
    );
    assert_eq!(history[0].after.as_ref().unwrap()["package"], "Bohol Countryside Tour");
    assert_eq!(history[1].before, Some(json!({ "capacity": 12 })));
    assert_eq!(history[1].after, Some(json!({ "capacity": 20 })));
    assert_eq!(history[1].actor_id, Some(manager.id));

    Ok(())
}

#[laravel::test]
async fn impossible_departures_are_refused(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let package = TourPackage::factory().create().await?;
    let archived = create!(TourPackage::factory() { status: PackageStatus::Archived }).await?;
    let other = isla_verde("someone@example.com").await?;

    let cases = [
        (json!({ "tour_package_id": null }), "tour_package_id"),
        (json!({ "tour_package_id": archived.id }), "tour_package_id"),
        (json!({ "tour_package_id": other.package.id }), "tour_package_id"),
        (json!({ "departs_on": "2027-02-30" }), "departs_on"),
        (
            json!({ "departs_on": "2026-12-31", "decision_on": "2026-12-31" }),
            "departs_on",
        ),
        (
            json!({ "departs_on": "2027-01-01", "decision_on": "2027-01-01" }),
            "departs_on",
        ),
        (json!({ "departure_time": "25:00" }), "departure_time"),
        (json!({ "min_pax": 0 }), "min_pax"),
        (json!({ "own_price_centavos": 50 }), "own_price_centavos"),
        (json!({ "capacity": 3 }), "capacity"),
        (json!({ "decision_on": "2027-06-16" }), "decision_on"),
    ];

    for (changes, field) in cases {
        app.post("/departures")
            .json(form(&package, changes))
            .acting_as(&manager)
            .await
            .assert_invalid(&[field]);
    }

    app.assert_database_count("departures", 1).await;

    Ok(())
}

#[laravel::test]
async fn departures_on_the_same_date_have_their_own_seats(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let package = TourPackage::factory().create().await?;

    for capacity in [10, 14] {
        app.post("/departures")
            .json(form(&package, json!({ "capacity": capacity })))
            .acting_as(&manager)
            .await
            .assert_redirect();
    }

    let departures = Departure::query().order_by(Departure::id.asc()).get().await?;
    app.put(format!("/departures/{}", departures[0].id))
        .json(form(&package, json!({ "capacity": 11 })))
        .acting_as(&manager)
        .await
        .assert_redirect();

    let capacities = Departure::query().order_by(Departure::id.asc()).get().await?;
    assert_eq!(capacities[0].capacity, 11);
    assert_eq!(capacities[1].capacity, 14);

    Ok(())
}

/// Tries every button on every status, so nothing outside BR-6a can happen.
#[laravel::test]
async fn only_the_agreed_status_changes_are_possible(app: Application) -> laravel::Result<()> {
    use DepartureStatus::*;

    let manager = manager(&app).await?;
    let allowed = [
        (Draft, "publication", Scheduled),
        (Scheduled, "confirmation", Confirmed),
        (Confirmed, "completion", Completed),
        (Scheduled, "cancellation", Cancelled),
        (Confirmed, "cancellation", Cancelled),
    ];

    for status in [Draft, Scheduled, Confirmed, Completed, Cancelled, Moved] {
        for action in ACTIONS {
            let day = if action == "completion" {
                date(2026, 12, 1)
            } else {
                date(2027, 6, 15)
            };
            let departure = create!(Departure::factory().status(status) { departs_on: day, decision_on: day }).await?;
            let response = press(&app, &manager, &departure, action).await;

            match allowed.iter().find(|(from, by, _)| (*from, *by) == (status, action)) {
                Some((_, _, next)) => {
                    response.assert_redirect();
                    assert_eq!(status_of(&departure).await?, *next);
                    app.assert_database_has("audit_logs", json!({ "area": "departure", "subject_id": departure.id }))
                        .await;
                }
                None => {
                    response.assert_invalid(&["status"]);
                    assert_eq!(status_of(&departure).await?, status, "{action} on {status:?}");
                    app.assert_database_missing("audit_logs", json!({ "subject_id": departure.id }))
                        .await;
                }
            }
        }
    }

    Ok(())
}

#[laravel::test]
async fn only_a_published_package_with_a_future_date_can_be_scheduled(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let unpublished = Departure::factory()
        .for_(Departure::tour_package, TourPackage::factory())
        .create()
        .await?;
    let past = create!(Departure::factory() {
        departs_on: date(2027, 1, 1),
        decision_on: date(2027, 1, 1),
    })
    .await?;

    for departure in [unpublished, past] {
        press(&app, &manager, &departure, "publication")
            .await
            .assert_invalid(&["status"]);
        assert_eq!(status_of(&departure).await?, DepartureStatus::Draft);
    }

    Ok(())
}

#[laravel::test]
async fn a_trip_is_completed_only_after_it_leaves_in_philippine_time(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    // 8:00 on 10 January in the Philippines is midnight in UTC...
    let departure = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        departs_on: date(2027, 1, 10),
        decision_on: date(2027, 1, 3),
    })
    .await?;

    app.travel_to("2027-01-09T23:59:59Z".parse::<Timestamp>()?);
    press(&app, &manager, &departure, "completion")
        .await
        .assert_invalid(&["status"]);

    app.travel_to("2027-01-10T00:00:00Z".parse::<Timestamp>()?);
    press(&app, &manager, &departure, "completion").await.assert_redirect();
    assert_eq!(status_of(&departure).await?, DepartureStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn the_date_is_fixed_once_scheduled_but_the_seats_are_not(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let package = TourPackage::factory().published().create().await?;
    let another = TourPackage::factory().published().create().await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: &package,
        departs_on: date(2027, 6, 15),
        decision_on: date(2027, 6, 8),
    })
    .await?;
    let save = |changes: Value| {
        app.put(format!("/departures/{}", departure.id))
            .json(form(&package, changes))
            .acting_as(&manager)
    };

    for changes in [
        json!({ "departs_on": "2027-06-16" }),
        json!({ "departure_time": "09:00" }),
        json!({ "tour_package_id": another.id }),
    ] {
        save(changes).await.assert_invalid(&["status"]);
    }

    save(json!({ "capacity": 15, "min_pax": 5, "decision_on": "2027-06-10" }))
        .await
        .assert_redirect();
    let saved = Departure::find_or_fail(departure.id).await?;
    assert_eq!((saved.capacity, saved.min_pax), (15, 5));
    assert_eq!(saved.departs_on, date(2027, 6, 15));

    press(&app, &manager, &departure, "cancellation")
        .await
        .assert_redirect();
    save(json!({ "capacity": 20 })).await.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn cancelling_needs_a_reason_and_keeps_the_departure(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let departure = Departure::factory().status(DepartureStatus::Scheduled).create().await?;
    let url = format!("/departures/{}/cancellation", departure.id);

    app.post(&url)
        .json(json!({ "reason": "  " }))
        .acting_as(&manager)
        .await
        .assert_invalid(&["reason"]);
    assert_eq!(status_of(&departure).await?, DepartureStatus::Scheduled);

    app.post(&url)
        .json(json!({ "reason": "Coast guard closed the port" }))
        .acting_as(&manager)
        .await
        .assert_redirect();
    let cancelled = Departure::find_or_fail(departure.id).await?;
    assert_eq!(cancelled.status, DepartureStatus::Cancelled);
    assert_eq!(
        cancelled.cancellation_reason.as_deref(),
        Some("Coast guard closed the port")
    );

    Ok(())
}

#[laravel::test]
async fn only_a_draft_can_be_deleted(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let draft = Departure::factory().create().await?;
    let scheduled = Departure::factory().status(DepartureStatus::Scheduled).create().await?;
    let delete = |departure: &Departure| app.delete(format!("/departures/{}", departure.id)).acting_as(&manager);

    delete(&draft).await.assert_redirect_to("/departures");
    delete(&scheduled).await.assert_invalid(&["status"]);

    app.assert_model_missing(&draft).await;
    app.assert_model_exists(&scheduled).await;
    app.assert_database_has(
        "audit_logs",
        json!({ "action": "departure_deleted", "subject_id": draft.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_list_changes_day_at_midnight_in_the_philippines(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;

    for (day, status) in [
        (9, DepartureStatus::Confirmed),
        (10, DepartureStatus::Scheduled),
        (11, DepartureStatus::Cancelled),
    ] {
        create!(Departure::factory().status(status) {
            departs_on: date(2027, 1, day),
            decision_on: date(2027, 1, 2),
        })
        .await?;
    }

    // Still 9 January in UTC, and already 10 January in the Philippines...
    app.travel_to("2027-01-09T16:00:00Z".parse::<Timestamp>()?);

    for (address, day) in [
        ("/departures", "2027-01-10"),
        ("/departures?show=past", "2027-01-09"),
        ("/departures?show=cancelled", "2027-01-11"),
    ] {
        app.get(address)
            .acting_as(&manager)
            .await
            .assert_inertia()
            .has_count("departures.data", 1)
            .equals("departures.data.0.departs_on", day);
    }

    Ok(())
}

/// A foreign key ignores row policies, so the key itself has to include the company.
#[laravel::test]
async fn the_database_refuses_another_companys_package(_app: Application) -> laravel::Result<()> {
    let home = red_carabao().await?;
    let other = isla_verde("someone@example.com").await?;

    let attempt = tenancy::within(Tenant::Company(home.id), async || {
        db::query!(
            "INSERT INTO departures (tour_package_id, departs_on, departure_time, min_pax, capacity, decision_on)
             VALUES ({other.package.id}, '2027-06-15', '08:00', 1, 2, '2027-06-08')"
        )
        .statement()
        .await
    })
    .await;

    let message = attempt.unwrap_err().to_string();
    assert!(
        message.contains("departures_company_id_tour_package_id_foreign"),
        "{message}"
    );

    Ok(())
}
