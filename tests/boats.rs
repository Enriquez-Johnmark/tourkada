//! W16.1 and W16.2: a group books a whole boat, and nobody else gets it on those days. `tests/seat_races.rs` has the
//! people who try at the same moment.

use app::actions::{boat_photos, boats, seats};
use app::jobs::CheckDepartures;
use app::mail::GuestMail;
use app::models::{
    AuditAction, AuditLog, BlackoutDate, BoatClosure, BoatPhoto, BoatTrip, Booking, Company, Departure,
    DepartureStatus, Guest, ItineraryDay, Payment, SeatState, TourPackage, User, Vehicle, VehicleKind,
};
use app::pictures;
use app::testing::{isla_verde, red_carabao};
use laravel::http::client::Attachment;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines. MB Amihan carries 10 guests by day and
/// 6 at night. The whole boat costs ₱50,000 for two and ₱5,000 for each extra guest, for a day trip and for a trip of
/// three days.
struct Harbor {
    company: Company,
    manager: User,
    boat: Vehicle,
    day_trip: TourPackage,
    long_trip: TourPackage,
    mail: MailFake,
}

async fn harbor(app: &Application) -> laravel::Result<Harbor> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        rents_boats: true,
        takes_online_bookings: true,
        contact_email: "office@red-carabao.test",
        booking_terms: "Bring a valid ID.",
    })
    .await?;
    let boat = create!(Vehicle::factory().offered() { name: "MB Amihan", slug: "mb-amihan" }).await?;
    let day_trip = create!(TourPackage::factory().published() { title: "Lagoons", slug: "lagoons" }).await?;
    let long_trip = create!(TourPackage::factory().published() {
        title: "El Nido to Coron",
        slug: "el-nido-to-coron",
        itinerary: vec![ItineraryDay { title: "At sea".into(), ..ItineraryDay::default() }; 3],
    })
    .await?;

    for package in [&day_trip, &long_trip] {
        create!(BoatTrip::factory() { vehicle: &boat, tour_package: package }).await?;
    }

    Ok(Harbor {
        company,
        manager: User::factory().create().await?,
        boat,
        day_trip,
        long_trip,
        mail: mail::fake(),
    })
}

impl Harbor {
    /// Book as the page does, with the terms and the total that it shows.
    async fn book(&self, app: &Application, trip: &TourPackage, day: Date, email: &str, guests: i64) -> TestResponse {
        let path = format!("/boats/mb-amihan/book?trip={}&day={day}", trip.slug);
        let page = app.get(&path).await;
        let mut offer = String::new();
        page.assert_inertia().satisfies("offer", |shown: String| {
            offer = shown;
            true
        });
        let mut group = vec![json!({
            "first_name": "Maya",
            "last_name": "Santos",
            "birthday": "1990-05-04",
            "nationality": "PH",
            "address": "12 Mabini Street, Cebu City",
            "email": email,
            "contact_number": "+63 917 555 0101",
        })];
        group.resize(
            usize::try_from(guests).unwrap(),
            json!({ "last_name": "Santos", "birthday": "1992-05-04", "nationality": "PH" }),
        );

        app.post(&path)
            .json(json!({
                "guests": group,
                "emergency_contact_name": "Rosa Santos",
                "emergency_contact_number": "+63 917 555 0144",
                "accepts_terms": true,
                "offer": offer,
                "total_centavos": 5_000_000 + 500_000 * (guests - 2).max(0),
            }))
            .await
    }

    async fn send(&self, app: &Application, method: &str, path: String, form: Value) -> TestResponse {
        let request = match method {
            "POST" => app.post(path),
            "PUT" => app.put(path),
            _ => app.delete(path),
        };

        request.json(form).acting_as(&self.manager).await
    }

    async fn free_days(&self, trip: &TourPackage) -> laravel::Result<Vec<Date>> {
        boats::free_days(self.boat.id, trip).await
    }

    /// Everyone in this booking has paid.
    async fn confirm(&self, app: &Application, booking: &Booking) {
        self.send(app, "POST", format!("/bookings/{}/confirmation", booking.id), json!({}))
            .await
            .assert_redirect();
    }

    /// A trip that anyone can join, with this boat on it.
    async fn shared_trip(&self, app: &Application, day: Date) -> laravel::Result<(Departure, TestResponse)> {
        let trip = shared(&self.day_trip, day).await?;
        let answer = self
            .send(
                app,
                "PUT",
                format!("/departures/{}/vehicles", trip.id),
                json!({ "vehicle_ids": [self.boat.id] }),
            )
            .await;

        Ok((trip, answer))
    }
}

async fn shared(package: &TourPackage, day: Date) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: package,
        departs_on: day,
        decision_on: day,
        min_pax: 1,
    })
    .await
}

async fn latest_booking() -> laravel::Result<Booking> {
    Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .order_by(Booking::id.desc())
        .first_or_fail()
        .await
}

/// Those who still come, in the order that they were added.
fn coming(booking: &Booking) -> Vec<&Guest> {
    let mut guests: Vec<&Guest> = booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .collect();
    guests.sort_by_key(|guest| guest.id);

    guests
}

fn prices(booking: &Booking) -> Vec<i64> {
    coming(booking).iter().map(|guest| guest.price_centavos).collect()
}

#[laravel::test]
async fn nobody_sees_boats_until_an_admin_turns_them_on(app: Application) -> laravel::Result<()> {
    let mut harbor = harbor(&app).await?;
    let company = &mut harbor.company;
    update!(company { rents_boats: false }).await?;
    let office = format!("/vehicles/{}", harbor.boat.id);

    for path in [
        "/boats",
        "/boats/mb-amihan",
        "/boats/mb-amihan/book?trip=lagoons&day=2027-02-01",
    ] {
        app.get(path).await.assert_not_found();
    }

    for path in ["offer", "days"] {
        app.get(format!("{office}/{path}"))
            .acting_as(&harbor.manager)
            .await
            .assert_not_found();
    }

    app.get("/").await.assert_inertia().equals("site.has.boats", false);
    app.get("/tours/lagoons").await.assert_inertia().has_count("boats", 0);
    assert!(!app.get("/sitemap.xml").await.text().contains("/boats"));

    let admin = User::factory().admin().create().await?;
    app.put("/settings/site/features")
        .json(json!({ "rents_boats": true }))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.get("/").await.assert_inertia().equals("site.has.boats", true);
    app.get("/boats")
        .await
        .assert_inertia()
        .has_count("boats", 1)
        .equals("boats.0.name", "MB Amihan")
        .equals("boats.0.price.price_centavos", 5_000_000);
    app.get("/tours/lagoons")
        .await
        .assert_inertia()
        .equals("boats.0.slug", "mb-amihan");
    assert!(app.get("/sitemap.xml").await.text().contains("/boats/mb-amihan"));

    Ok(())
}

#[laravel::test]
async fn the_office_puts_a_boat_on_the_site(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let boat = create!(Vehicle::factory() { name: "Señorita II", kind: VehicleKind::Boat, seats: 8 }).await?;
    let van = Vehicle::factory().create().await?;
    let path = format!("/vehicles/{}/offer", boat.id);
    let price = |package: &TourPackage, included: i64| {
        json!({
            "tour_package_id": package.id,
            "price_centavos": 1_200_000,
            "included_guests": included,
            "extra_guest_centavos": 150_000,
        })
    };
    let save = async |form: Value| harbor.send(&app, "PUT", path.clone(), form).await;

    app.get(format!("/vehicles/{}/offer", van.id))
        .acting_as(&harbor.manager)
        .await
        .assert_not_found();
    app.get(&path)
        .acting_as(&harbor.manager)
        .await
        .assert_inertia()
        .equals("url", Value::Null)
        .has_count("packages", 2);

    // A boat needs a trip, a trip is there once, and the boat has to carry who is in the price...
    save(json!({ "is_offered": true })).await.assert_invalid(&["trips"]);
    save(json!({ "trips": [price(&harbor.day_trip, 9)] }))
        .await
        .assert_invalid(&["trips.0.included_guests"]);
    save(json!({ "trips": [price(&harbor.day_trip, 2), price(&harbor.day_trip, 2)] }))
        .await
        .assert_invalid(&["trips.1.tour_package_id"]);
    save(json!({ "trips": [{ "tour_package_id": 0, "price_centavos": 100, "included_guests": 1, "extra_guest_centavos": 0 }] }))
        .await
        .assert_invalid(&["trips.0.tour_package_id"]);
    // Nobody can sleep on it yet...
    save(json!({ "trips": [price(&harbor.long_trip, 2)] }))
        .await
        .assert_invalid(&["trips.0.tour_package_id"]);

    save(json!({
        "is_offered": true,
        "description": "A wooden boat with a shaded deck.",
        "length": "18 m",
        "cabins": 2,
        "overnight_guests": 4,
        "videos": [{ "title": "On board", "url": "https://www.youtube.com/watch?v=aqz-KE-bpKQ" }],
        "trips": [price(&harbor.day_trip, 2), price(&harbor.long_trip, 2)],
    }))
    .await
    .assert_redirect();
    let entries = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::VehicleUpdated))
        .order_by(AuditLog::id.desc())
        .get()
        .await?;
    assert_eq!(
        entries[0].after,
        Some(json!({ "trips": [
            "Lagoons: ₱12,000.00 for 2 guests, ₱1,500.00 for each extra guest",
            "El Nido to Coron: ₱12,000.00 for 2 guests, ₱1,500.00 for each extra guest",
        ] }))
    );

    app.get("/boats/senorita-ii")
        .await
        .assert_inertia()
        .equals("boat.cabins", 2)
        .has_count("boat.videos", 1)
        .has_count("trips", 2)
        .equals("trips.0.price.most", 8)
        .equals("trips.1.price.most", 4);

    // A second boat with the same name gets an address of its own, and a boat on the site stays a boat...
    let twin = create!(Vehicle::factory() { name: "Senorita II", kind: VehicleKind::Boat, seats: 8 }).await?;
    harbor
        .send(
            &app,
            "PUT",
            format!("/vehicles/{}/offer", twin.id),
            json!({ "is_offered": true, "trips": [price(&harbor.day_trip, 2)] }),
        )
        .await
        .assert_redirect();
    app.get(format!("/boats/senorita-ii-{}", twin.id)).await.assert_ok();
    harbor
        .send(
            &app,
            "PUT",
            format!("/vehicles/{}", twin.id),
            json!({ "name": "Senorita II", "kind": "road", "seats": 8 }),
        )
        .await
        .assert_invalid(&["kind"]);

    // Off the site again, with its trips and prices kept...
    save(json!({ "is_offered": false, "trips": [price(&harbor.day_trip, 2)] }))
        .await
        .assert_redirect();
    app.get("/boats/senorita-ii").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_group_books_a_whole_boat(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let day = date(2027, 2, 1);

    app.get("/boats/mb-amihan?trip=el-nido-to-coron")
        .await
        .assert_inertia()
        .equals("chosen", 1)
        .equals("trips.0.price.included_guests", 2)
        .satisfies("trips.0.free_days", |days: Vec<Date>| {
            // Booking closes a day before the trip leaves...
            days.first() == Some(&date(2027, 1, 3)) && days.contains(&day)
        });
    app.get("/boats/mb-amihan/book?trip=lagoons&day=2027-02-01&guests=99")
        .await
        .assert_inertia()
        .equals("guests", 10)
        .equals("date.price_centavos", 5_000_000)
        .equals("date.availability", "open");

    harbor
        .book(&app, &harbor.day_trip, day, "maya@example.com", 4)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    assert_eq!(booking.state(), SeatState::Held);
    assert_eq!(prices(&booking), [5_000_000, 0, 500_000, 500_000]);
    assert_eq!(coming(&booking)[3].rate_name.as_deref(), Some("Extra guest"));
    assert_eq!(booking.total(), 6_000_000);
    assert_eq!(coming(&booking)[0].held_until, Some("2027-01-02T01:00:00Z".parse()?));
    let trip = &booking.departure;
    assert_eq!((trip.departs_on, trip.capacity, trip.is_private), (day, 10, true));
    assert!(
        harbor.mail.sent::<GuestMail>()[0]
            .html()
            .unwrap()
            .contains("your boat until")
    );

    // Nobody else gets the boat, joins the trip, or finds it...
    app.get("/bookings/create")
        .acting_as(&harbor.manager)
        .await
        .assert_inertia()
        .has_count("departures.data", 0);
    app.get("/boats/mb-amihan/book?trip=lagoons&day=2027-02-01")
        .await
        .assert_inertia()
        .equals("date.availability", "closed");
    harbor
        .book(&app, &harbor.day_trip, day, "ben@example.com", 2)
        .await
        .assert_invalid(&["day"]);
    app.get(format!("/book/{}", trip.id)).await.assert_not_found();
    app.get("/tours/lagoons").await.assert_inertia().has_count("dates", 0);
    harbor
        .send(
            &app,
            "POST",
            format!("/departures/{}/bookings", trip.id),
            json!({
                "source": "walk_in",
                "seats": [{ "rate_name": null, "count": 1 }],
                "last_name": "Reyes",
                "contact_number": "+63 917 555 0101",
                "status": "held",
            }),
        )
        .await
        .assert_invalid(&["status"]);
    assert_eq!(Booking::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_long_trip_closes_every_one_of_its_days(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    harbor
        .book(&app, &harbor.long_trip, date(2027, 2, 10), "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");

    let february = |days: Vec<Date>, from: i8, to: i8| -> Vec<i8> {
        days.into_iter()
            .filter(|day| day.year() == 2027 && day.month() == 2 && (from..=to).contains(&day.day()))
            .map(Date::day)
            .collect()
    };
    assert_eq!(
        february(harbor.free_days(&harbor.day_trip).await?, 7, 14),
        [7, 8, 9, 13, 14]
    );
    // Another trip of three days can't end in it either...
    assert_eq!(
        february(harbor.free_days(&harbor.long_trip).await?, 6, 14),
        [6, 7, 13, 14]
    );

    // Only six can sleep on board...
    let path = "/boats/mb-amihan/book?trip=el-nido-to-coron&day=2027-03-01";
    app.get(path).await.assert_inertia().equals("max_guests", 6);
    harbor
        .book(&app, &harbor.long_trip, date(2027, 3, 1), "ben@example.com", 7)
        .await
        .assert_invalid(&["guests"]);

    // Days that don't exist, are over or too far ahead...
    for day in [date(2026, 12, 1), date(2027, 1, 2), date(2028, 2, 1)] {
        harbor
            .book(&app, &harbor.day_trip, day, "ben@example.com", 2)
            .await
            .assert_invalid(&["day"]);
    }

    Ok(())
}

#[laravel::test]
async fn a_shared_trip_and_a_whole_boat_never_share_a_day(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let (shared_day, booked_day) = (date(2027, 2, 1), date(2027, 2, 5));
    let (_, answer) = harbor.shared_trip(&app, shared_day).await?;
    answer.assert_redirect();
    let free = harbor.free_days(&harbor.day_trip).await?;
    assert!(!free.contains(&shared_day) && free.contains(&booked_day));
    harbor
        .book(&app, &harbor.day_trip, shared_day, "maya@example.com", 2)
        .await
        .assert_invalid(&["day"]);

    // And the other way around, also when a draft moves to that day...
    harbor
        .book(&app, &harbor.day_trip, booked_day, "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    let (_, answer) = harbor.shared_trip(&app, booked_day).await?;
    answer.assert_invalid(&["vehicle_ids"]);
    let (mut draft, answer) = harbor.shared_trip(&app, date(2027, 2, 6)).await?;
    answer.assert_redirect();
    update!(draft {
        status: DepartureStatus::Draft
    })
    .await?;
    let form = |day: Date| {
        json!({
            "tour_package_id": harbor.day_trip.id,
            "departs_on": day,
            "departure_time": "08:00",
            "min_pax": 1,
            "capacity": 12,
            "decision_on": day,
        })
    };
    let path = format!("/departures/{}", draft.id);
    harbor
        .send(&app, "PUT", path.clone(), form(booked_day))
        .await
        .assert_invalid(&["vehicle_ids"]);
    harbor
        .send(&app, "PUT", path, form(date(2027, 2, 7)))
        .await
        .assert_redirect();

    // The group's own trip keeps its boat, and its details...
    let booking = latest_booking().await?;
    let own = format!("/departures/{}", booking.departure_id);
    harbor
        .send(&app, "PUT", format!("{own}/vehicles"), json!({ "vehicle_ids": [] }))
        .await
        .assert_invalid(&["vehicle_ids"]);
    harbor
        .send(&app, "PUT", own, form(date(2027, 2, 20)))
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_trip_cannot_get_longer_into_the_days_of_a_group(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let (_, answer) = harbor.shared_trip(&app, date(2027, 2, 4)).await?;
    answer.assert_redirect();
    harbor
        .book(&app, &harbor.long_trip, date(2027, 2, 5), "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    assert!(boats::refuse_longer(&harbor.day_trip).await.is_ok());
    let mut longer = harbor.day_trip.clone();
    let day = ItineraryDay {
        title: "At sea".into(),
        ..ItineraryDay::default()
    };
    update!(longer {
        itinerary: vec![day; 2]
    })
    .await?;
    assert!(boats::refuse_longer(&longer).await.is_err());

    Ok(())
}

#[laravel::test]
async fn the_office_closes_days(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let path = format!("/vehicles/{}/closures", harbor.boat.id);
    let close = async |from: Date, to: Date| {
        harbor
            .send(
                &app,
                "POST",
                path.clone(),
                json!({ "starts_on": from, "ends_on": to, "reason": "New engine" }),
            )
            .await
    };
    close(date(2027, 2, 3), date(2027, 2, 1))
        .await
        .assert_invalid(&["ends_on"]);
    close(date(2027, 2, 1), date(2027, 2, 3)).await.assert_redirect();
    let free = harbor.free_days(&harbor.day_trip).await?;
    assert!(!free.contains(&date(2027, 2, 2)) && free.contains(&date(2027, 2, 4)));
    harbor
        .book(&app, &harbor.day_trip, date(2027, 2, 2), "maya@example.com", 2)
        .await
        .assert_invalid(&["day"]);
    assert!(!app.get("/boats/mb-amihan").await.text().contains("New engine"));

    // A day when the company runs nothing is closed for boats too...
    create!(BlackoutDate::factory() { starts_on: date(2027, 2, 9), ends_on: date(2027, 2, 9) }).await?;
    assert!(!harbor.free_days(&harbor.day_trip).await?.contains(&date(2027, 2, 9)));

    // Days with a trip can't close...
    harbor
        .book(&app, &harbor.long_trip, date(2027, 2, 14), "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    close(date(2027, 2, 16), date(2027, 2, 20))
        .await
        .assert_invalid(&["starts_on"]);
    app.get(format!("/vehicles/{}/days", harbor.boat.id))
        .acting_as(&harbor.manager)
        .await
        .assert_inertia()
        .has_count("closures", 1)
        .equals("busy.0.last_day", "2027-02-16")
        .equals("busy.0.is_whole", true)
        .equals("busy.0.guests", 2);

    let closure = BoatClosure::query().first_or_fail().await?;
    harbor
        .send(&app, "DELETE", format!("/boat-closures/{}", closure.id), json!({}))
        .await
        .assert_redirect();
    assert!(harbor.free_days(&harbor.day_trip).await?.contains(&date(2027, 2, 2)));

    Ok(())
}

#[laravel::test]
async fn an_unpaid_boat_is_free_again_after_a_day(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let day = date(2027, 2, 1);
    let pay = async |booking: &Booking| {
        harbor
            .send(
                &app,
                "POST",
                format!("/bookings/{}/payments", booking.id),
                json!({ "way": "Cash", "amount_centavos": 5_000_000, "paid_on": "2027-01-02" }),
            )
            .await
            .assert_redirect();
    };
    let state = async |booking: &Booking| -> laravel::Result<SeatState> {
        let mut booking = Booking::find_or_fail(booking.id).await?;
        booking.load(Booking::guests).await?;

        Ok(booking.state())
    };

    harbor
        .book(&app, &harbor.day_trip, day, "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    let first = latest_booking().await?;
    // One at a time for each guest...
    harbor
        .book(&app, &harbor.day_trip, date(2027, 2, 2), "maya@example.com", 2)
        .await
        .assert_invalid(&["guests.0.email"]);
    app.travel(25.hours());
    assert!(harbor.free_days(&harbor.day_trip).await?.contains(&day));
    harbor
        .book(&app, &harbor.day_trip, day, "ben@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    let second = latest_booking().await?;

    // Money that comes too late doesn't bring the boat back, by any way...
    pay(&first).await;
    assert_eq!(state(&first).await?, SeatState::Expired);
    harbor
        .send(&app, "POST", format!("/bookings/{}/confirmation", first.id), json!({}))
        .await
        .assert_invalid(&["status"]);
    harbor
        .send(&app, "POST", format!("/bookings/{}/hold", first.id), json!({}))
        .await;
    assert_eq!(state(&first).await?, SeatState::Expired);
    pay(&second).await;
    assert_eq!(state(&second).await?, SeatState::Confirmed);

    // While the boat is still free, late money counts...
    harbor
        .book(&app, &harbor.day_trip, date(2027, 2, 10), "cruz@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    let third = latest_booking().await?;
    app.travel(30.hours());
    assert_eq!(state(&third).await?, SeatState::Expired);
    pay(&third).await;
    assert_eq!(state(&third).await?, SeatState::Confirmed);

    Ok(())
}

#[laravel::test]
async fn one_connection_cannot_hold_every_boat(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;

    for day in 1..=3 {
        harbor
            .book(
                &app,
                &harbor.day_trip,
                date(2027, 2, day),
                &format!("guest{day}@example.com"),
                2,
            )
            .await
            .assert_redirect_to("/booked");
    }

    harbor
        .book(&app, &harbor.day_trip, date(2027, 2, 4), "guest4@example.com", 2)
        .await
        .assert_invalid(&["status"]);
    assert!(harbor.free_days(&harbor.day_trip).await?.contains(&date(2027, 2, 4)));

    Ok(())
}

#[laravel::test]
async fn trips_that_nobody_paid_for_are_cleared_away(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let mut trips = Vec::new();

    for (day, email) in [(1, "maya@example.com"), (2, "ben@example.com"), (3, "cruz@example.com")] {
        harbor
            .book(&app, &harbor.day_trip, date(2027, 2, day), email, 2)
            .await
            .assert_redirect_to("/booked");
        trips.push(latest_booking().await?);
    }

    harbor.confirm(&app, &trips[1]).await;
    create!(Payment::factory() { booking: &trips[2] }).await?;
    let statuses = async || -> laravel::Result<Vec<DepartureStatus>> {
        Ok(Departure::query()
            .order_by(Departure::id.asc())
            .get()
            .await?
            .into_iter()
            .map(|trip| trip.status)
            .collect())
    };

    app.travel(30.hours());
    app.job(CheckDepartures).await.assert_succeeded();
    assert_eq!(statuses().await?, [DepartureStatus::Scheduled; 3]);
    // The payment of the third one still waits for someone to look at it...
    app.travel(20.hours());
    app.job(CheckDepartures).await.assert_succeeded();
    assert_eq!(
        statuses().await?,
        [
            DepartureStatus::Cancelled,
            DepartureStatus::Scheduled,
            DepartureStatus::Scheduled
        ]
    );
    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::DepartureCancelled);

    Ok(())
}

#[laravel::test]
async fn whoever_leaves_or_leads_the_boat_keeps_its_price(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    harbor
        .book(&app, &harbor.day_trip, date(2027, 2, 1), "maya@example.com", 3)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    harbor.confirm(&app, &booking).await;
    let path = format!("/bookings/{}", booking.id);

    // One more guest costs the extra price, whatever the form says...
    harbor
        .send(
            &app,
            "POST",
            format!("{path}/guests"),
            json!({ "last_name": "Lim", "rate_name": "Included in the boat", "status": "confirmed" }),
        )
        .await
        .assert_redirect();
    assert_eq!(prices(&latest_booking().await?), [5_000_000, 0, 500_000, 500_000]);

    // The one whose place is in the price leaves, so an extra place goes...
    let included = booking
        .guests
        .iter()
        .find(|guest| guest.price_centavos == 0)
        .unwrap()
        .id;
    harbor
        .send(
            &app,
            "POST",
            format!("{path}/guests/{included}/cancellation"),
            json!({ "asked_on": "2027-01-01", "reason": "Ill" }),
        )
        .await
        .assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(booking.total(), 5_500_000);

    // A new lead guest carries the price of the boat...
    let next = booking
        .guests
        .iter()
        .find(|guest| !guest.is_lead && guest.cancelled_at.is_none())
        .unwrap();
    let mut next = Guest::find_or_fail(next.id).await?;
    update!(next {
        first_name: "Lea",
        email: "lea@example.com",
        contact_number: "+63 917 555 0102"
    })
    .await?;
    harbor
        .send(&app, "PUT", format!("{path}/guests/{}/lead", next.id), json!({}))
        .await
        .assert_redirect();
    assert_eq!(Guest::find_or_fail(next.id).await?.price_centavos, 5_000_000);
    assert_eq!(latest_booking().await?.total(), 5_500_000);

    // They don't come, and the others sail: the boat still costs the same...
    let mut lead = Guest::find_or_fail(next.id).await?;
    update!(lead {
        no_show_at: laravel::now().timestamp()
    })
    .await?;
    let booking = latest_booking().await?;
    let lead = booking.guests.iter().find(|guest| guest.is_lead).unwrap();
    assert_eq!(booking.owed_by(lead, booking.departure.departs_on)?, 5_000_000);

    Ok(())
}

#[laravel::test]
async fn the_office_books_a_boat_for_someone_who_calls(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let plan = async |day: Date| {
        harbor
            .send(
                &app,
                "POST",
                format!("/vehicles/{}/departures", harbor.boat.id),
                json!({ "tour_package_id": harbor.day_trip.id, "day": day }),
            )
            .await
    };
    let day = date(2027, 2, 1);
    plan(day).await.assert_redirect();
    // Nobody has the boat before the booking is saved...
    assert!(harbor.free_days(&harbor.day_trip).await?.contains(&day));
    let trip = Departure::query().first_or_fail().await?;
    let path = format!("/departures/{}/bookings", trip.id);
    app.get(format!("{path}/create"))
        .acting_as(&harbor.manager)
        .await
        .assert_inertia()
        .equals("included_guests", 2);
    let form = json!({
        "source": "phone",
        "seats": [{ "rate_name": null, "count": 3 }],
        "last_name": "Reyes",
        "contact_number": "+63 917 555 0101",
        "status": "held",
    });
    harbor.send(&app, "POST", path, form.clone()).await.assert_redirect();
    assert_eq!(prices(&latest_booking().await?), [5_000_000, 0, 500_000]);
    assert!(!harbor.free_days(&harbor.day_trip).await?.contains(&day));

    // A guest was faster on the site while someone at the office was typing...
    let day = date(2027, 2, 2);
    plan(day).await.assert_redirect();
    let trip = Departure::query()
        .order_by(Departure::id.desc())
        .first_or_fail()
        .await?;
    harbor
        .book(&app, &harbor.day_trip, day, "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    harbor
        .send(&app, "POST", format!("/departures/{}/bookings", trip.id), form)
        .await
        .assert_invalid(&["status"]);
    assert_eq!(seats::taken_on(&trip).await?.total(), 0);

    Ok(())
}

#[laravel::test]
async fn the_office_moves_a_group_to_another_day(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let (from, to, busy) = (date(2027, 2, 1), date(2027, 2, 8), date(2027, 2, 20));

    for (day, email) in [(busy, "ben@example.com"), (from, "maya@example.com")] {
        harbor
            .book(&app, &harbor.day_trip, day, email, 2)
            .await
            .assert_redirect_to("/booked");
    }

    let booking = latest_booking().await?;
    harbor.confirm(&app, &booking).await;
    let path = format!("/departures/{}/boat-day", booking.departure_id);
    let move_to = async |day: Date| {
        harbor
            .send(&app, "PUT", path.clone(), json!({ "day": day, "asked_by_group": true }))
            .await
    };

    for day in [from, busy, date(2026, 12, 1)] {
        move_to(day).await.assert_invalid(&["day"]);
    }

    move_to(to).await.assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(booking.departure.departs_on, to);
    // They pay the fee of the day they left, if they cancel later...
    assert_eq!((booking.total(), booking.days_left_when_moved), (5_000_000, Some(31)));
    let free = harbor.free_days(&harbor.day_trip).await?;
    assert!(free.contains(&from) && !free.contains(&to));
    let subject = "Your trip is now on Monday, February 8, 2027";
    assert!(
        harbor
            .mail
            .sent::<GuestMail>()
            .iter()
            .any(|sent| sent.subject() == subject)
    );

    // Only groups with a boat to themselves...
    let shared = shared(&harbor.day_trip, from).await?;
    harbor
        .send(
            &app,
            "PUT",
            format!("/departures/{}/boat-day", shared.id),
            json!({ "day": to }),
        )
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_group_chooses_another_free_day_after_bad_weather(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let (from, to, busy) = (date(2027, 2, 1), date(2027, 2, 8), date(2027, 2, 9));

    for (day, email) in [(busy, "ben@example.com"), (from, "maya@example.com")] {
        harbor
            .book(&app, &harbor.day_trip, day, email, 3)
            .await
            .assert_redirect_to("/booked");
    }

    let booking = latest_booking().await?;
    harbor.confirm(&app, &booking).await;
    harbor
        .send(
            &app,
            "POST",
            format!("/departures/{}/cancellation", booking.departure_id),
            json!({ "reason": "Typhoon" }),
        )
        .await
        .assert_redirect();
    let link = harbor
        .mail
        .sent::<GuestMail>()
        .iter()
        .rev()
        .find_map(|sent| sent.mailable().answer_url.clone())
        .expect("an email with a link");
    app.get(&link)
        .await
        .assert_inertia()
        .satisfies("other_dates", |dates: Vec<Value>| {
            let days: Vec<&str> = dates.iter().filter_map(|date| date["departs_on"].as_str()).collect();

            days.contains(&"2027-02-08") && !days.contains(&"2027-02-09") && !days.contains(&"2027-02-01")
        });
    let choose = async |day: Date| {
        app.post(&link)
            .json(json!({ "choice": "other_date", "day": day }))
            .await
    };
    choose(busy).await.assert_invalid(&["day"]);
    choose(to).await.assert_redirect();

    let booking = Booking::query()
        .with((Booking::guests, Booking::departure))
        .find_or_fail(booking.id)
        .await?;
    assert_eq!(
        (booking.departure.departs_on, booking.state()),
        (to, SeatState::Confirmed)
    );
    assert_eq!(
        (booking.departure.boat_id, booking.total()),
        (Some(harbor.boat.id), 5_500_000)
    );
    assert!(!harbor.free_days(&harbor.day_trip).await?.contains(&to));

    Ok(())
}

#[laravel::test]
async fn a_customer_adds_a_guest_at_the_extra_price(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    harbor
        .book(&app, &harbor.day_trip, date(2027, 2, 1), "maya@example.com", 1)
        .await
        .assert_redirect_to("/booked");
    let mut booking = latest_booking().await?;

    // The price covers two, so the second one is free and the third one isn't...
    for (coming, price) in [(1, 0), (2, 500_000)] {
        assert_eq!(booking.departure.boat_rate(coming).unwrap().price_centavos, price);
        harbor
            .send(
                &app,
                "POST",
                format!("/bookings/{}/guests", booking.id),
                json!({ "last_name": "Santos", "status": "held" }),
            )
            .await
            .assert_redirect();
        booking = latest_booking().await?;
        assert_eq!(prices(&booking).last(), Some(&price));
    }

    Ok(())
}

#[laravel::test]
async fn another_companys_boats_stay_there(app: Application) -> laravel::Result<()> {
    let harbor = harbor(&app).await?;
    let mut other = isla_verde("owner@isla-verde.test").await?;
    let company = &mut other.company;
    update!(company { rents_boats: true }).await?;

    app.get("http://isla-verde.tourkada.test/boats/mb-amihan")
        .await
        .assert_not_found();
    // Its trips can't be chosen for our boat...
    harbor
        .send(
            &app,
            "PUT",
            format!("/vehicles/{}/offer", harbor.boat.id),
            json!({ "is_offered": true, "trips": [{
                "tour_package_id": other.package.id,
                "price_centavos": 1_200_000,
                "included_guests": 2,
                "extra_guest_centavos": 0,
            }] }),
        )
        .await
        .assert_invalid(&["trips.0.tour_package_id"]);

    Ok(())
}

#[laravel::test]
async fn the_office_shows_a_boat_in_photos(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let harbor = harbor(&app).await?;
    let add = async |description: &str| {
        app.post(format!("/vehicles/{}/photos", harbor.boat.id))
            .acting_as(&harbor.manager)
            .attach("photo", Attachment::fake_image("boat.png", 30, 20))
            .form([("description", description)])
            .await
    };
    let shown = async || -> laravel::Result<Vec<String>> {
        Ok(boat_photos::all(harbor.boat.id)
            .await?
            .into_iter()
            .map(|photo| photo.description)
            .collect())
    };

    for description in ["The deck", "A cabin", "The boat at anchor"] {
        add(description).await.assert_redirect();
    }

    let photos = boat_photos::all(harbor.boat.id).await?;
    let path = |photo: &BoatPhoto| format!("/boat-photos/{}", photo.id);
    harbor
        .send(
            &app,
            "PUT",
            format!("{}/position", path(&photos[2])),
            json!({ "position": 0 }),
        )
        .await
        .assert_redirect();
    harbor
        .send(
            &app,
            "PUT",
            path(&photos[1]),
            json!({ "description": "The front cabin" }),
        )
        .await
        .assert_redirect();
    assert_eq!(shown().await?, ["The boat at anchor", "The deck", "The front cabin"]);
    app.get("/boats")
        .await
        .assert_inertia()
        .equals("boats.0.photo.description", "The boat at anchor");

    let file = photos[0].files().remove(0);
    app.get(format!("/pictures/{file}")).await.assert_ok();
    disk.assert_exists(&pictures::path(&file).await?).await;
    harbor
        .send(&app, "DELETE", path(&photos[0]), json!({}))
        .await
        .assert_redirect();
    disk.assert_missing(&pictures::path(&file).await?).await;
    assert_eq!(shown().await?, ["The boat at anchor", "The front cabin"]);

    BoatPhoto::factory()
        .for_(BoatPhoto::vehicle, &harbor.boat)
        .count(17)
        .create()
        .await?;
    add("The twentieth").await.assert_valid(&["photo"]);
    add("One too many").await.assert_invalid(&["photo"]);

    Ok(())
}
