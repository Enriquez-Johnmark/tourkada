use app::models::{
    AuditAction, AuditLog, Booking, Departure, DepartureStatus, Guest, ItineraryDay, Room, TourPackage, User,
};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

/// Every test starts on 1 January 2027. The trip leaves on 4 January and takes two nights.
struct Office {
    package: TourPackage,
    trip: Departure,
    marco: User,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let day = ItineraryDay {
        title: "A day".to_owned(),
        description: None,
        ..ItineraryDay::default()
    };
    let package = create!(TourPackage::factory().published() {
        slug: "bohol-three-days",
        itinerary: vec![day.clone(), day.clone(), day],
    })
    .await?;

    Ok(Office {
        trip: trip(&package).await?,
        package,
        marco: User::factory().create().await?,
    })
}

async fn trip(package: &TourPackage) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Confirmed) {
        tour_package: package,
        departs_on: date(2027, 1, 4),
        decision_on: date(2027, 1, 4),
    })
    .await
}

impl Office {
    fn path(&self, end: &str) -> String {
        format!("/departures/{}/{end}", self.trip.id)
    }

    async fn add(&self, app: &Application, name: &str, sleeps: i32, count: usize) -> TestResponse {
        app.post(self.path("rooms"))
            .json(json!({ "name": name, "sleeps": sleeps, "count": count }))
            .acting_as(&self.marco)
            .await
    }

    async fn assign(&self, app: &Application, guests: Value) -> TestResponse {
        app.put(self.path("room-guests"))
            .json(json!({ "guests": guests }))
            .acting_as(&self.marco)
            .await
    }

    async fn guest(&self, booking: &Booking, name: &str) -> laravel::Result<Guest> {
        create!(Guest::factory().confirmed() {
            booking: booking,
            first_name: None::<String>,
            last_name: name,
            nationality: "PH",
        })
        .await
    }
}

async fn rooms() -> laravel::Result<Vec<Room>> {
    Room::query().order_by(Room::id.asc()).get().await
}

#[laravel::test]
async fn every_guest_is_in_one_room_or_named_as_without_one(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let booking = create!(Booking::factory() { departure: &office.trip }).await?;
    let ana = office.guest(&booking, "Ana").await?;
    let ben = office.guest(&booking, "Ben").await?;
    let mut gone = office.guest(&booking, "Gone").await?;
    update!(gone {
        cancelled_at: laravel::now(),
        cancellation_reason: "Ill"
    })
    .await?;

    office
        .add(&app, "Twin", 2, 2)
        .await
        .assert_redirect_to(office.path("rooms"));
    office.add(&app, "Twin", 2, 1).await.assert_redirect();
    office.add(&app, "Twin", 2, 1).await.assert_invalid(&["name"]);
    office.add(&app, "Twin", 2, 1_000).await.assert_invalid(&["count"]);
    let rooms = rooms().await?;
    let names: Vec<&str> = rooms.iter().map(|room| room.name.as_str()).collect();
    assert_eq!(names, ["Twin 1", "Twin 2", "Twin"]);

    office
        .assign(
            &app,
            json!([{ "guest_id": ana.id, "room_id": rooms[0].id }, { "guest_id": ben.id, "room_id": null }]),
        )
        .await
        .assert_redirect();
    app.get(office.path("rooms"))
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .component("departures/Rooms")
        .equals("nights", 2)
        .has_count("guests", 2)
        .equals("guests.0.name", "Ana")
        .equals("guests.0.room_id", rooms[0].id)
        .equals("guests.1.room_id", Value::Null);

    // The guide can tell them where to go...
    app.get(office.path("check-in"))
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals("bookings.0.guests.0.room", "Twin 1");

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::RoomsChanged);
    assert_eq!(
        entry.after.unwrap()["rooms"],
        json!(["Twin: 0", "Twin 1: 1", "Twin 2: 0"])
    );

    app.delete(office.path(&format!("rooms/{}", rooms[0].id)))
        .acting_as(&office.marco)
        .await
        .assert_redirect();
    assert_eq!(Guest::find_or_fail(ana.id).await?.room_id, None);

    Ok(())
}

#[laravel::test]
async fn the_hotel_gets_a_list(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let booking = create!(Booking::factory() { departure: &office.trip, reference: "ABCD2345" }).await?;
    let ana = office.guest(&booking, "Ana").await?;
    let mut ben = office.guest(&booking, "Ben").await?;
    update!(ben {
        email: "ben@example.com"
    })
    .await?;
    office.add(&app, "Family room", 4, 1).await.assert_redirect();
    let room = rooms().await?.remove(0);
    office
        .assign(&app, json!([{ "guest_id": ana.id, "room_id": room.id }]))
        .await
        .assert_redirect();

    let list = app.get(office.path("rooms/export")).acting_as(&office.marco).await;
    list.assert_ok()
        .assert_download("rooms-bohol-three-days-2027-01-04.csv");
    let text = list.text();
    let lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();

    assert_eq!(lines.len(), 3, "{text}");
    assert!(lines[1].contains("Family room") && lines[1].contains("Ana") && lines[1].contains("ABCD2345"));
    assert!(lines[2].contains("No room") && lines[2].contains("Ben"));
    assert!(!text.contains("ben@example.com"), "a hotel needs only names");

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::GuestListExported);

    Ok(())
}

#[laravel::test]
async fn rooms_stay_with_their_own_date(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut booking = create!(Booking::factory() { departure: &office.trip }).await?;
    let ana = office.guest(&booking, "Ana").await?;
    office.add(&app, "Twin", 2, 1).await.assert_redirect();
    let room = rooms().await?.remove(0);
    let other = trip(&office.package).await?;
    let elsewhere = create!(Room::factory() { departure: &other }).await?;

    office
        .assign(&app, json!([{ "guest_id": ana.id, "room_id": elsewhere.id }]))
        .await
        .assert_invalid(&["guests"]);
    app.delete(office.path(&format!("rooms/{}", elsewhere.id)))
        .acting_as(&office.marco)
        .await
        .assert_not_found();

    office
        .assign(&app, json!([{ "guest_id": ana.id, "room_id": room.id }]))
        .await
        .assert_redirect();
    update!(booking { departure_id: other.id }).await?;
    app.get(format!("/departures/{}/rooms", other.id))
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals("guests.0.room_id", Value::Null);

    let mut trip = office.trip.clone();
    update!(trip {
        status: DepartureStatus::Completed
    })
    .await?;
    office.add(&app, "Late", 2, 1).await.assert_invalid(&["status"]);

    Ok(())
}
