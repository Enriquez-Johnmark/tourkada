use app::actions::vehicles::{Shortage, shortages};
use app::models::{
    AuditAction, AuditLog, Booking, Departure, DepartureStatus, Guest, TourPackage, User, Vehicle, VehicleKind,
};
use app::testing::red_carabao;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines.
async fn manager(app: &Application) -> laravel::Result<User> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    User::factory().create().await
}

async fn trip(day: Date) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: TourPackage::factory().published(),
        departs_on: day,
        decision_on: day,
        min_pax: 1,
    })
    .await
}

async fn vehicle(name: &str, kind: VehicleKind, seats: i32) -> laravel::Result<Vehicle> {
    create!(Vehicle::factory() { name: name, kind: kind, seats: seats }).await
}

async fn assign(app: &Application, manager: &User, trip: &Departure, ids: &[u64]) -> TestResponse {
    app.put(format!("/departures/{}/vehicles", trip.id))
        .json(json!({ "vehicle_ids": ids }))
        .acting_as(manager)
        .await
}

async fn latest_entry() -> laravel::Result<AuditLog> {
    AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await
}

#[laravel::test]
async fn a_manager_keeps_the_list_of_vans_and_boats(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let add = async |name: &str, seats: i64| {
        app.post("/vehicles")
            .json(json!({ "name": name, "kind": "boat", "seats": seats }))
            .acting_as(&manager)
            .await
    };

    add("MB Amihan", 0).await.assert_invalid(&["seats"]);
    add("MB Amihan", 20).await.assert_redirect();
    add("MB Amihan", 12).await.assert_invalid(&["name"]);
    let boat = Vehicle::query().first_or_fail().await?;
    let path = format!("/vehicles/{}", boat.id);

    // Its own name isn't taken by another one...
    app.put(&path)
        .json(json!({ "name": "MB Amihan", "kind": "boat", "seats": 18 }))
        .acting_as(&manager)
        .await
        .assert_redirect_to("/vehicles");
    assert_eq!(Vehicle::find_or_fail(boat.id).await?.seats, 18);
    let entry = latest_entry().await?;
    assert_eq!(
        (entry.action, entry.after),
        (AuditAction::VehicleUpdated, Some(json!({ "seats": 18 })))
    );

    app.post(format!("{path}/retirement"))
        .acting_as(&manager)
        .await
        .assert_redirect();
    assert_eq!(latest_entry().await?.action, AuditAction::VehicleRetired);
    let trip = trip(date(2027, 2, 1)).await?;
    assign(&app, &manager, &trip, &[boat.id])
        .await
        .assert_invalid(&["vehicle_ids"]);
    app.get(format!("/departures/{}/edit", trip.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("vehicles", 0);

    app.delete(format!("{path}/retirement"))
        .acting_as(&manager)
        .await
        .assert_redirect();
    assign(&app, &manager, &trip, &[boat.id]).await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_page_warns_when_a_boat_is_needed_twice(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let boat = vehicle("MB Amihan", VehicleKind::Boat, 20).await?;
    let morning = trip(date(2027, 2, 1)).await?;
    assign(&app, &manager, &morning, &[boat.id]).await.assert_redirect();
    assert_eq!(latest_entry().await?.after, Some(json!({ "vehicles": ["MB Amihan"] })));

    for (day, warnings) in [(1, 1), (2, 0)] {
        let other = trip(date(2027, 2, day)).await?;
        app.get(format!("/departures/{}/edit", other.id))
            .acting_as(&manager)
            .await
            .assert_inertia()
            .equals("vehicles.0.name", "MB Amihan")
            .has_count("vehicles.0.other_trips", warnings);
        // It is only a warning...
        assign(&app, &manager, &other, &[boat.id]).await.assert_redirect();
    }

    let finished = create!(Departure::factory().status(DepartureStatus::Completed) {}).await?;
    assign(&app, &manager, &finished, &[boat.id])
        .await
        .assert_invalid(&["vehicle_ids"]);

    Ok(())
}

#[laravel::test]
async fn today_names_trips_with_more_guests_than_seats(app: Application) -> laravel::Result<()> {
    let manager = manager(&app).await?;
    let van = vehicle("White van", VehicleKind::Road, 14).await?;
    let boat = vehicle("MB Amihan", VehicleKind::Boat, 2).await?;
    let trip = trip(date(2027, 1, 4)).await?;
    let booking = create!(Booking::factory() { departure: &trip }).await?;
    create!(Guest::factory().lead().confirmed() { booking: &booking }).await?;
    create!(Guest::factory() { booking: &booking }).await?;
    assign(&app, &manager, &trip, &[van.id, boat.id])
        .await
        .assert_redirect();
    let today = async || app.get("/portal").acting_as(&manager).await;
    today().await.assert_inertia().has_count("crowded", 0);

    create!(Guest::factory() { booking: &booking }).await?;
    today()
        .await
        .assert_inertia()
        .has_count("crowded", 1)
        .equals("crowded.0.shortages", json!([{ "kind": "boat", "seats": 2 }]));

    // The guide sees what to look for at the meeting point...
    app.get(format!("/departures/{}/check-in", trip.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("trip.vehicles", 2);

    Ok(())
}

#[laravel::test]
async fn seats_on_the_road_and_on_the_water_never_add_up(_app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let van = vehicle("White van", VehicleKind::Road, 14).await?;
    let car = vehicle("Car", VehicleKind::Road, 4).await?;
    let boat = vehicle("MB Amihan", VehicleKind::Boat, 16).await?;
    let boats_have_16 = Shortage {
        kind: VehicleKind::Boat,
        seats: 16,
    };

    assert!(shortages([], 18).is_empty());
    assert!(shortages([&van, &car], 18).is_empty());
    assert_eq!(shortages([&van, &car, &boat], 18), [boats_have_16]);
    assert_eq!(shortages([&van, &boat], 17).len(), 2);

    Ok(())
}
