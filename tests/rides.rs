//! W16.3: guests book a private van with its driver, and no van ever has two rides at once. `tests/seat_races.rs` has
//! the people who try at the same moment.

use app::actions::{boats, rides, seats};
use app::jobs::CheckDepartures;
use app::mail::{GuestMail, StaffAlert};
use app::models::{
    AuditAction, AuditLog, BlackoutDate, BoatClosure, Booking, Company, Departure, DepartureStatus, FeeStep, Guest,
    PackageStatus, Ride, SeatState, TourPackage, User, Vehicle, VehicleKind,
};
use app::testing::{isla_verde, red_carabao};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines. The small van has 4 seats and the large
/// one 12. Both drive from the airport to El Nido in 5 hours, for ₱6,000, and need 6 more to be back and rested. Guests
/// choose a pick-up from 6 in the morning until 8 in the evening. The way back is a ride of its own.
struct Garage {
    company: Company,
    manager: User,
    small: Vehicle,
    large: Vehicle,
    ride: Ride,
    back: Ride,
    mail: MailFake,
}

const THERE: &str = "airport-to-el-nido";
const BACK: &str = "el-nido-to-airport";

async fn garage(app: &Application) -> laravel::Result<Garage> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        rents_vans: true,
        takes_online_bookings: true,
        contact_email: "office@red-carabao.test",
        booking_terms: "Bring a valid ID.",
        cancellation_policy: "Tell us as soon as you can.",
    })
    .await?;
    let small = create!(Vehicle::factory() { name: "Small van", kind: VehicleKind::Road, seats: 4 }).await?;
    let large = create!(Vehicle::factory() { name: "Large van", kind: VehicleKind::Road, seats: 12 }).await?;
    let there = create!(TourPackage::factory().ride() { title: "Airport to El Nido", slug: THERE }).await?;
    let ride = create!(Ride::factory() { tour_package: &there, starts_from: "Airport", goes_to: "El Nido" }).await?;
    let away = create!(TourPackage::factory().ride() { title: "El Nido to Airport", slug: BACK }).await?;
    let back = create!(Ride::factory() { tour_package: &away, starts_from: "El Nido", goes_to: "airport" }).await?;

    for ride in [&ride, &back] {
        ride.vehicles().sync([small.id, large.id]).await?;
    }

    Ok(Garage {
        company,
        manager: User::factory().create().await?,
        small,
        large,
        ride,
        back,
        mail: mail::fake(),
    })
}

impl Garage {
    /// Book as the page does, with the terms and the price that it shows.
    async fn book(
        &self,
        app: &Application,
        slug: &str,
        day: Date,
        time: &str,
        email: &str,
        guests: i64,
    ) -> TestResponse {
        let path = format!("/vans/{slug}/book?day={day}&time={time}&guests={guests}");
        let mut offer = String::new();
        app.get(&path)
            .await
            .assert_inertia()
            .satisfies("offer", |shown: String| {
                offer = shown;
                true
            });

        app.post(&path)
            .json(json!({
                "first_name": "Maya",
                "last_name": "Santos",
                "email": email,
                "contact_number": "+63 917 555 0101",
                "pickup_address": "Terminal 1, arrivals",
                "dropoff_address": "Blue Door Inn, Rizal Street",
                "flight_number": "PR 2787",
                "accepts_terms": true,
                "offer": offer,
                "total_centavos": 600_000,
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

    async fn confirm(&self, app: &Application, booking: &Booking) {
        self.send(app, "POST", format!("/bookings/{}/confirmation", booking.id), json!({}))
            .await
            .assert_redirect();
    }

    /// The times of a day that guests can choose.
    async fn times(&self, app: &Application, day: Date, guests: i32) -> Vec<String> {
        let mut times = Vec::new();
        app.get(format!("/vans/{THERE}?day={day}&guests={guests}"))
            .await
            .assert_inertia()
            .satisfies("times", |shown: Vec<String>| {
                times = shown;
                true
            });

        times
    }

    fn ride_form(&self) -> Value {
        json!({
            "starts_from": "Airport",
            "goes_to": "Port Barton",
            "minutes": 180,
            "minutes_before": 30,
            "minutes_after": 210,
            "first_pickup": "07:00",
            "last_pickup": "18:00",
            "price_centavos": 450_000,
            "included": ["Fuel", "Tolls"],
            "waiting": "₱400 for each hour",
            "vehicle_ids": [self.small.id],
            "downpayment_percent": 30,
            "free_days": 2,
            "booking_cutoff_hours": 12,
            "is_offered": true,
        })
    }
}

async fn shared(day: Date, van: &Vehicle) -> laravel::Result<Departure> {
    let trip = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        departs_on: day,
        decision_on: day,
        min_pax: 1,
    })
    .await?;
    trip.vehicles().attach(van).await?;

    Ok(trip)
}

async fn latest_booking() -> laravel::Result<Booking> {
    Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .order_by(Booking::id.desc())
        .first_or_fail()
        .await
}

fn lead(booking: &Booking) -> &Guest {
    booking.guests.iter().find(|guest| guest.is_lead).unwrap()
}

#[laravel::test]
async fn nobody_sees_vans_until_an_admin_turns_them_on(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let mut company = garage.company.clone();
    update!(company { rents_vans: false }).await?;
    let admin = User::factory().admin().create().await?;
    let ride = garage.ride.id;

    for path in [
        "/vans".to_owned(),
        format!("/vans/{THERE}"),
        format!("/vans/{THERE}/book?day=2027-02-01"),
    ] {
        app.get(path).await.assert_not_found();
    }

    for path in [
        "/rides".to_owned(),
        format!("/rides/{ride}/edit"),
        "/ride-bookings/create".to_owned(),
    ] {
        app.get(path).acting_as(&garage.manager).await.assert_not_found();
    }

    app.get("/").await.assert_inertia().equals("site.has.rides", false);
    let mut form = json!({ "rents_vans": true, "takes_online_bookings": true });
    app.get("/settings/site/features")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("features", |features: Value| {
            form = features;
            form["rents_vans"] = json!(true);
            true
        });
    app.put("/settings/site/features")
        .json(form)
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.get("/vans")
        .await
        .assert_inertia()
        .equals("site.has.rides", true)
        .has_count("rides", 2)
        .equals("rides.0.price_centavos", 600_000)
        .equals("rides.0.most", 12);
    app.get("/sitemap.xml").await.assert_see(&format!("/vans/{THERE}"));

    // A ride is no trip, so no list of trips has it...
    app.get("/").await.assert_dont_see("Airport to El Nido");
    app.get(format!("/tours/{THERE}")).await.assert_not_found();
    app.get("/packages")
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .has_count("packages.data", 0);
    let package = garage.ride.tour_package_id;
    app.get(format!("/packages/{package}/edit"))
        .acting_as(&garage.manager)
        .await
        .assert_not_found();
    garage
        .send(&app, "POST", format!("/packages/{package}/copies"), json!({}))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_office_puts_a_ride_on_the_site(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let boat = create!(Vehicle::factory() { kind: VehicleKind::Boat }).await?;
    let with = |field: &str, value: Value| {
        let mut form = garage.ride_form();
        form[field] = value;
        form
    };

    for (field, value) in [
        ("last_pickup", json!("06:00")),
        ("vehicle_ids", json!([])),
        ("vehicle_ids", json!([boat.id])),
        ("price_centavos", json!(0)),
        ("free_days", json!(0)),
    ] {
        garage
            .send(&app, "POST", "/rides".to_owned(), with(field, value))
            .await
            .assert_invalid(&[field]);
    }

    garage
        .send(&app, "POST", "/rides".to_owned(), garage.ride_form())
        .await
        .assert_redirect();
    let ride = Ride::query()
        .with((Ride::tour_package, Ride::vehicles))
        .order_by(Ride::id.desc())
        .first_or_fail()
        .await?;
    let package = &ride.tour_package;
    assert_eq!(package.title, "Airport to Port Barton");
    assert_eq!(package.slug, "airport-to-port-barton");
    assert_eq!(
        (package.downpayment_percent, package.base_price_centavos),
        (Some(30), 450_000)
    );
    assert_eq!(package.exclusions.to_vec(), ["Parking"]);
    assert_eq!(package.cancellation_fees.as_ref().unwrap()[0].days_before, 2);
    app.get("/vans/airport-to-port-barton")
        .await
        .assert_inertia()
        .equals("ride.most", 4)
        .equals("ride.not_included", ["Parking"])
        // Only the office needs to know how long a van drives empty...
        .missing("ride.minutes_after")
        .missing("ride.vans");

    // Hours instead of a place, and off the site for now...
    let path = format!("/rides/{}", ride.id);
    let mut hours = with("goes_to", Value::Null);
    hours["minutes"] = json!(270);
    hours["is_offered"] = json!(false);
    garage.send(&app, "PUT", path.clone(), hours).await.assert_redirect();
    let package = TourPackage::find_or_fail(package.id).await?;
    assert_eq!(package.title, "Airport: van and driver for 4 hours 30 minutes");
    app.get(format!("/vans/{}", package.slug)).await.assert_not_found();
    app.get("/rides")
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .has_count("rides", 3);
    app.get(format!("{path}/edit"))
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .equals("ride.minutes", 270)
        .equals("ride.free_days", 2);

    garage
        .send(&app, "DELETE", path.clone(), json!({}))
        .await
        .assert_redirect();
    assert_eq!(
        TourPackage::find_or_fail(package.id).await?.status,
        PackageStatus::Archived
    );
    app.get(format!("{path}/edit"))
        .acting_as(&garage.manager)
        .await
        .assert_not_found();

    let actions: Vec<AuditAction> = AuditLog::query()
        .filter(AuditLog::subject_id.eq(package.id))
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(
        actions,
        [
            AuditAction::RideAdded,
            AuditAction::RideUpdated,
            AuditAction::RideRemoved
        ]
    );

    Ok(())
}

#[laravel::test]
async fn a_guest_books_a_whole_van(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let day = date(2027, 2, 1);

    app.get(format!("/vans/{THERE}?guests=99"))
        .await
        .assert_inertia()
        .equals("guests", 12)
        .satisfies("free_days", |days: Vec<Date>| {
            // Booking closes 24 hours before, and tomorrow still has pick-ups after 9 in the morning...
            days.first() == Some(&date(2027, 1, 2)) && days.contains(&day)
        });
    let tomorrow = garage.times(&app, date(2027, 1, 2), 2).await;
    assert_eq!(tomorrow.first().unwrap(), "09:30");
    let times = garage.times(&app, day, 2).await;
    assert_eq!((times[0].as_str(), times[1].as_str()), ("06:00", "06:30"));
    assert_eq!(times.last().unwrap(), "20:00");

    garage
        .book(&app, THERE, day, "14:30", "maya@example.com", 3)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    let trip = &booking.departure;
    assert_eq!((booking.state(), booking.total()), (SeatState::Held, 600_000));
    assert_eq!(booking.guests.len(), 3);
    assert_eq!(lead(&booking).held_until, Some("2027-01-02T01:00:00Z".parse()?));
    // The smallest van that fits, from the pick-up until it is back and rested...
    assert_eq!(trip.boat_id, Some(garage.small.id));
    assert_eq!(
        trip.busy()?,
        ("2027-02-01T06:30:00Z".parse()?, "2027-02-01T17:30:00Z".parse()?)
    );
    assert_eq!(
        booking.pickup_address.as_deref().map(String::as_str),
        Some("Terminal 1, arrivals")
    );
    assert_eq!(booking.flight_number.as_deref().map(String::as_str), Some("PR 2787"));
    assert!(booking.terms_accepted_at.is_some());

    // Nobody proved that this address is theirs, so the first email repeats nothing that they typed...
    let first = garage.mail.sent::<GuestMail>()[0].html().unwrap().to_owned();
    assert!(first.contains("your van until") && first.contains("Airport to El Nido"));
    assert!(!first.contains("Terminal 1") && !first.contains("Blue Door") && !first.contains("PR 2787"));
    garage.confirm(&app, &booking).await;
    garage
        .send(
            &app,
            "POST",
            format!("/bookings/{}/confirmation-email", booking.id),
            json!({}),
        )
        .await
        .assert_redirect();
    let last = garage
        .mail
        .sent::<GuestMail>()
        .last()
        .unwrap()
        .html()
        .unwrap()
        .to_owned();
    assert!(last.contains("Terminal 1, arrivals") && last.contains("Blue Door Inn") && last.contains("PR 2787"));

    // Whoever isn't in the van can't find it...
    app.get(format!("/book/{}", trip.id)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_form_asks_for_little_and_checks_it(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let path = format!("/vans/{THERE}/book?day=2027-02-01&time=10:00&guests=2");
    app.post(&path)
        .json(json!({ "accepts_terms": false }))
        .await
        .assert_invalid(&[
            "last_name",
            "email",
            "contact_number",
            "pickup_address",
            "accepts_terms",
        ]);
    let form = |changes: Value| {
        let mut form = json!({
            "last_name": "Santos",
            "email": "maya@example.com",
            "contact_number": "+63 917 555 0101",
            "pickup_address": "Terminal 1",
            "dropoff_address": "Blue Door Inn",
            "accepts_terms": true,
            "offer": "from before",
            "total_centavos": 600_000,
        });
        form.as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());
        form
    };
    app.post(&path)
        .json(form(json!({ "dropoff_address": null })))
        .await
        .assert_invalid(&["dropoff_address"]);
    app.post(&path)
        .json(form(json!({ "website": "https://example.com" })))
        .await
        .assert_invalid(&["status"]);
    // The price or terms changed while they typed...
    app.post(&path).json(form(json!({}))).await.assert_invalid(&["status"]);
    assert_eq!(Booking::query().count().await?, 0);
    assert_eq!(Departure::query().count().await?, 0);

    // A time between two steps, before the first one, or on a day without any...
    for (day, time) in [
        (date(2027, 2, 1), "10:15"),
        (date(2027, 2, 1), "05:30"),
        (date(2027, 1, 1), "18:00"),
    ] {
        garage
            .book(&app, THERE, day, time, "maya@example.com", 2)
            .await
            .assert_invalid(&["time"]);
    }

    Ok(())
}

#[laravel::test]
async fn a_van_never_has_two_rides_at_once(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let day = date(2027, 2, 1);
    let van = async |booking: &Booking| booking.departure.boat_id;

    // Both vans are gone from 6 in the morning until 5 in the afternoon...
    for email in ["maya@example.com", "ben@example.com"] {
        garage
            .book(&app, THERE, day, "06:00", email, 2)
            .await
            .assert_redirect_to("/booked");
    }

    assert_eq!(van(&latest_booking().await?).await, Some(garage.large.id));
    let times = garage.times(&app, day, 2).await;
    assert_eq!(times.first().unwrap(), "17:00");
    // ...and another route needs the same vans.
    garage
        .book(&app, BACK, day, "16:30", "cruz@example.com", 2)
        .await
        .assert_invalid(&["time"]);
    garage
        .book(&app, BACK, day, "17:00", "cruz@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    assert_eq!(van(&latest_booking().await?).await, Some(garage.small.id));

    // That one comes back at 4 in the morning, so the first pick-up of the next day still works...
    assert_eq!(garage.times(&app, date(2027, 2, 2), 2).await[0], "06:00");
    // A large group needs the large van, which is free in the evening.
    assert_eq!(garage.times(&app, day, 9).await[0], "17:00");
    garage
        .book(&app, THERE, day, "20:00", "dela@example.com", 9)
        .await
        .assert_redirect_to("/booked");
    // It is away until 7 in the morning now.
    assert_eq!(garage.times(&app, date(2027, 2, 2), 9).await[0], "07:00");

    Ok(())
}

#[laravel::test]
async fn a_shared_trip_a_closed_day_and_a_day_off_come_first(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let (busy, closed, off) = (date(2027, 2, 1), date(2027, 2, 3), date(2027, 2, 5));
    let mut draft = shared(busy, &garage.large).await?;
    update!(draft {
        status: DepartureStatus::Draft
    })
    .await?;
    garage
        .send(
            &app,
            "POST",
            format!("/vehicles/{}/closures", garage.large.id),
            json!({ "starts_on": closed, "ends_on": closed, "reason": "New brakes" }),
        )
        .await
        .assert_redirect();
    assert_eq!(BoatClosure::query().count().await?, 1);
    create!(BlackoutDate::factory() { starts_on: off, ends_on: off }).await?;

    // The small van still drives...
    assert!(!garage.times(&app, busy, 4).await.is_empty());
    assert!(garage.times(&app, busy, 5).await.is_empty());
    assert!(garage.times(&app, closed, 5).await.is_empty());
    assert!(garage.times(&app, off, 1).await.is_empty());
    // An evening ride on the day before would come back too late.
    assert_eq!(garage.times(&app, date(2027, 1, 31), 5).await.last().unwrap(), "13:00");

    // With a ride, the van can't join a shared trip or have its day closed...
    let day = date(2027, 2, 10);
    garage
        .book(&app, THERE, day, "14:00", "maya@example.com", 8)
        .await
        .assert_redirect_to("/booked");
    let trip = shared(day, &garage.small).await?;
    let path = format!("/departures/{}/vehicles", trip.id);
    garage
        .send(&app, "PUT", path, json!({ "vehicle_ids": [garage.large.id] }))
        .await
        .assert_invalid(&["vehicle_ids"]);
    // It is back at 1 in the morning, so the next day counts too.
    garage
        .send(
            &app,
            "POST",
            format!("/vehicles/{}/closures", garage.large.id),
            json!({ "starts_on": date(2027, 2, 11), "ends_on": date(2027, 2, 12) }),
        )
        .await
        .assert_invalid(&["starts_on"]);
    app.get(format!("/vehicles/{}/days", garage.large.id))
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .satisfies("busy", |busy: Vec<Value>| {
            busy.iter().any(|trip| trip["is_ride"] == true)
        });

    Ok(())
}

#[laravel::test]
async fn an_unpaid_van_is_free_again_after_a_day(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let day = date(2027, 2, 1);
    let book = async |slug: &str, time: &str, email: &str| garage.book(&app, slug, day, time, email, 8).await;

    book(THERE, "06:00", "maya@example.com")
        .await
        .assert_redirect_to("/booked");
    let first = latest_booking().await?;
    // Three may wait for money, so the way back fits in...
    book(BACK, "20:00", "maya@example.com")
        .await
        .assert_redirect_to("/booked");
    garage
        .book(&app, THERE, date(2027, 2, 8), "06:00", "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    garage
        .book(&app, THERE, date(2027, 2, 9), "06:00", "maya@example.com", 2)
        .await
        .assert_invalid(&["email"]);
    book(THERE, "07:00", "ben@example.com").await.assert_invalid(&["time"]);

    app.travel(25.hours());
    book(THERE, "07:00", "ben@example.com")
        .await
        .assert_redirect_to("/booked");
    garage
        .send(&app, "POST", format!("/bookings/{}/confirmation", first.id), json!({}))
        .await
        .assert_invalid(&["status"]);
    app.travel(50.hours());
    app.job(CheckDepartures).await.assert_succeeded();
    assert_eq!(
        Departure::find_or_fail(first.departure_id).await?.status,
        DepartureStatus::Cancelled
    );

    Ok(())
}

#[laravel::test]
async fn one_connection_cannot_hold_every_van(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;

    for ride in 0..6_i8 {
        garage
            .book(
                &app,
                THERE,
                date(2027, 2, 1 + ride),
                "10:00",
                &format!("guest{ride}@example.com"),
                1,
            )
            .await
            .assert_redirect_to("/booked");
    }

    garage
        .book(&app, THERE, date(2027, 2, 20), "10:00", "guest7@example.com", 1)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn the_way_back_is_filled_in_for_whoever_booked(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let booked = garage
        .book(&app, THERE, date(2027, 2, 1), "10:00", "maya@example.com", 3)
        .await;
    booked.assert_redirect_to("/booked");
    app.get("/booked")
        .with_cookies_from(&booked)
        .await
        .assert_inertia()
        .equals("way_back.title", "El Nido to Airport")
        .equals("way_back.url", format!("/vans/{BACK}?guests=3"))
        .equals("ride.pickup_address", "Terminal 1, arrivals");
    let path = format!("/vans/{BACK}/book?day=2027-02-05&time=10:00&guests=3");
    app.get(&path)
        .with_cookies_from(&booked)
        .await
        .assert_inertia()
        .equals("known.last_name", "Santos")
        .equals("known.pickup_address", "Blue Door Inn, Rizal Street")
        .equals("known.dropoff_address", "Terminal 1, arrivals")
        .equals("is_free", true);

    // Nobody else sees it, it fills in no other ride, and it doesn't stay on a shared computer...
    app.get(&path).await.assert_inertia().equals("known", Value::Null);
    app.get(format!("/vans/{THERE}/book?day=2027-02-05&time=10:00"))
        .with_cookies_from(&booked)
        .await
        .assert_inertia()
        .equals("known", Value::Null);
    app.travel(61.minutes());
    app.get(&path)
        .with_cookies_from(&booked)
        .await
        .assert_inertia()
        .equals("known", Value::Null);

    // Nothing to offer when no ride goes back.
    rides::remove(&garage.manager, garage.back.tour_package_id).await?;
    app.get("/booked")
        .with_cookies_from(&booked)
        .await
        .assert_inertia()
        .equals("way_back", Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_office_books_a_van_for_someone_who_calls(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let form = |time: &str, guests: i32| {
        json!({
            "ride_id": garage.ride.id,
            "day": "2027-01-01",
            "time": time,
            "guests": guests,
            "source": "phone",
            "last_name": "Reyes",
            "contact_number": "+63 917 555 0102",
            "pickup_address": "Harbor Inn",
            "status": "confirmed",
        })
    };
    let book = async |form: Value| garage.send(&app, "POST", "/ride-bookings".to_owned(), form).await;

    app.get("/ride-bookings/create")
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .has_count("rides", 2);
    // It is 9 in the morning...
    book(form("08:00", 2)).await.assert_invalid(&["time"]);
    book(form("22:00", 13)).await.assert_invalid(&["guests"]);
    // ...and the office can still sell today, at any minute.
    book(form("22:10", 2)).await.assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!((booking.state(), booking.total()), (SeatState::Confirmed, 600_000));
    assert_eq!(
        booking.pickup_address.as_deref().map(String::as_str),
        Some("Harbor Inn")
    );
    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .equals("ride.pickup_address", "Harbor Inn");

    // When the booking can't be saved, the van isn't taken either...
    let mut late = form("23:00", 2);
    late["status"] = json!("held");
    late["hold_until"] = json!("2026-12-31T08:00");
    book(late).await.assert_invalid(&["hold_until"]);
    assert_eq!(Departure::query().count().await?, 1);

    // What they say later about the ride is kept without its words.
    garage
        .send(
            &app,
            "PUT",
            format!("/bookings/{}", booking.id),
            json!({ "source": "phone", "pickup_address": "Pier 2", "flight_number": "5J 512" }),
        )
        .await
        .assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(booking.pickup_address.as_deref().map(String::as_str), Some("Pier 2"));
    let entries = AuditLog::query()
        .filter(AuditLog::subject_id.eq(booking.id))
        .get()
        .await?;
    let log = serde_json::to_string(&entries)?;
    assert!(log.contains("ride_details") && !log.contains("Pier 2") && !log.contains("5J 512"));

    Ok(())
}

#[laravel::test]
async fn the_office_moves_a_ride_and_gives_it_another_van(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let (from, to) = (date(2027, 2, 1), date(2027, 2, 8));
    garage
        .book(&app, THERE, from, "10:00", "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    garage.confirm(&app, &booking).await;
    let id = booking.departure_id;
    let mut third = create!(Vehicle::factory() { name: "Tiny van", kind: VehicleKind::Road, seats: 1 }).await?;
    shared(to, &garage.small).await?;

    app.get(format!("/departures/{id}/edit"))
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .has_count("other_vans", 1)
        .equals("other_vans.0.name", "Large van")
        .equals("group.booking_id", booking.id)
        .equals("group.reference", booking.reference.clone())
        .equals("group.guests", 2)
        .equals("group.is_held", false)
        .has("group.name")
        .has("group.contact_number")
        .has("group.ride.pickup_address");
    let switch = async |van: u64| {
        garage
            .send(
                &app,
                "PUT",
                format!("/departures/{id}/ride-van"),
                json!({ "vehicle_id": van }),
            )
            .await
    };
    switch(third.id).await.assert_invalid(&["vehicle_id"]);
    update!(third {
        seats: 6,
        retired_at: laravel::now()
    })
    .await?;
    switch(third.id).await.assert_invalid(&["vehicle_id"]);
    switch(garage.large.id).await.assert_redirect();
    switch(garage.small.id).await.assert_redirect();

    let move_to = async |day: Date, time: &str| {
        garage
            .send(
                &app,
                "PUT",
                format!("/departures/{id}/ride-time"),
                json!({ "day": day, "time": time, "asked_by_guest": true }),
            )
            .await
    };
    move_to(from, "10:00").await.assert_invalid(&["day"]);
    move_to(date(2026, 12, 1), "10:00").await.assert_invalid(&["day"]);
    // An hour later is no problem for its own van. On the new day that one has a shared trip, so another goes...
    move_to(from, "11:00").await.assert_redirect();
    assert_eq!(latest_booking().await?.departure.boat_id, Some(garage.small.id));
    move_to(to, "09:45").await.assert_redirect();
    let booking = latest_booking().await?;
    let trip = &booking.departure;
    assert_eq!((trip.departs_on, trip.departure_time.as_str()), (to, "09:45"));
    assert_eq!((trip.boat_id, trip.capacity), (Some(garage.large.id), 12));
    assert_eq!(
        trip.busy()?,
        ("2027-02-08T01:45:00Z".parse()?, "2027-02-08T12:45:00Z".parse()?)
    );
    assert_eq!(booking.days_left_when_moved, Some(31));
    assert!(
        garage
            .mail
            .sent::<GuestMail>()
            .iter()
            .any(|sent| sent.subject() == "Your ride is now on Monday, February 8, 2027")
    );

    // A van that is busy then can't take over, and a shared trip has no ride to change...
    switch(garage.small.id).await.assert_invalid(&["vehicle_id"]);
    let other = shared(date(2027, 3, 1), &garage.small).await?;

    for (path, form) in [
        ("ride-time", json!({ "day": to, "time": "10:00" })),
        ("ride-van", json!({ "vehicle_id": garage.large.id })),
    ] {
        garage
            .send(&app, "PUT", format!("/departures/{}/{path}", other.id), form)
            .await
            .assert_not_found();
    }

    // Guests know the ride by its name, so it stays.
    let mut form = garage.ride_form();
    let path = format!("/rides/{}", garage.ride.id);
    garage
        .send(&app, "PUT", path.clone(), form.clone())
        .await
        .assert_invalid(&["starts_from"]);
    form["goes_to"] = json!("El Nido");
    garage.send(&app, "PUT", path, form).await.assert_redirect();
    assert_eq!(latest_booking().await?.total(), 600_000);

    Ok(())
}

#[laravel::test]
async fn a_guest_chooses_another_day_when_the_company_cancels(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let (from, busy, to) = (date(2027, 2, 1), date(2027, 2, 2), date(2027, 2, 8));

    for (day, email) in [(busy, "ben@example.com"), (from, "maya@example.com")] {
        garage
            .book(&app, THERE, day, "10:00", email, 8)
            .await
            .assert_redirect_to("/booked");
    }

    let booking = latest_booking().await?;
    garage.confirm(&app, &booking).await;
    garage
        .send(
            &app,
            "POST",
            format!("/departures/{}/cancellation", booking.departure_id),
            json!({ "reason": "The road is closed" }),
        )
        .await
        .assert_redirect();
    let link = garage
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

            days.contains(&"2027-02-08") && !days.contains(&"2027-02-02")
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
    let trip = &booking.departure;
    assert_eq!((trip.departs_on, trip.departure_time.as_str()), (to, "10:00"));
    assert_eq!(
        (trip.boat_id, booking.state()),
        (Some(garage.large.id), SeatState::Confirmed)
    );
    assert_eq!(booking.total(), 600_000);

    Ok(())
}

#[laravel::test]
async fn cancelling_is_free_until_the_day_before(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let day = date(2027, 2, 1);
    garage
        .book(&app, THERE, day, "10:00", "maya@example.com", 3)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    let fees: Vec<FeeStep> = booking.cancellation_fees.to_vec();
    let percent = |days: i64| {
        fees.iter()
            .filter(|step| i64::from(step.days_before) <= days)
            .max_by_key(|step| step.days_before)
            .map(|step| step.percent)
    };
    assert_eq!([percent(5), percent(1), percent(0)], [Some(0), Some(0), Some(100)]);
    garage.confirm(&app, &booking).await;

    // The guest who leaves on the day still pays for the van, and nobody else in it does...
    app.travel_to("2027-02-01T00:00:00Z".parse::<Timestamp>()?);
    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&garage.manager)
        .await
        .assert_inertia()
        .satisfies("fees", |fees: Value| fees.to_string().contains("600000"));

    Ok(())
}

#[laravel::test]
async fn a_driver_sees_who_to_pick_up_and_where(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    garage
        .book(&app, THERE, date(2027, 2, 1), "10:00", "maya@example.com", 3)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    let [driver, other] = [
        User::factory().field_staff().create().await?,
        User::factory().field_staff().create().await?,
    ];
    booking.departure.staff().attach(&driver).await?;
    let check_in = format!("/departures/{}/check-in", booking.departure_id);

    // Not weeks before, and not for a van that nobody paid for...
    app.get("/portal")
        .acting_as(&driver)
        .await
        .assert_inertia()
        .equals("departures.0.ride", Value::Null);
    garage.confirm(&app, &booking).await;
    app.travel_to("2027-01-31T04:00:00Z".parse::<Timestamp>()?);
    app.get("/portal")
        .acting_as(&driver)
        .await
        .assert_inertia()
        .equals("departures.0.ride.name", "Maya Santos")
        .equals("departures.0.ride.contact_number", "+63 917 555 0101")
        .equals("departures.0.ride.pickup_address", "Terminal 1, arrivals")
        .equals("departures.0.ride.dropoff_address", "Blue Door Inn, Rizal Street")
        .equals("departures.0.ride.flight_number", "PR 2787")
        .equals("departures.0.ride.guests", 3);
    app.get(&check_in)
        .acting_as(&driver)
        .await
        .assert_inertia()
        .equals("ride.pickup_address", "Terminal 1, arrivals")
        .equals("pickups", Value::Null);
    app.get("/portal")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("departures", 0);
    app.get(&check_in).acting_as(&other).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_guest_changes_the_address_and_the_office_hears_it(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    garage
        .book(&app, THERE, date(2027, 2, 1), "10:00", "maya@example.com", 2)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    let found = app
        .post("/my-booking")
        .form([("reference", booking.reference.as_str()), ("last_name", "Santos")])
        .await;
    app.get("/my-booking")
        .with_cookies_from(&found)
        .await
        .assert_dont_see("Terminal 1");
    app.post("/my-booking/code").with_cookies_from(&found).await;
    let code = garage
        .mail
        .queued::<app::mail::OneTimeCode>()
        .last()
        .unwrap()
        .mailable()
        .code
        .clone();
    let opened = app
        .put("/my-booking/code")
        .with_cookies_from(&found)
        .form([("code", code.as_str())])
        .await;
    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_see("Terminal 1");

    // A ride has no emergency contact to ask for, but it needs a place...
    app.put("/my-booking")
        .with_cookies_from(&opened)
        .json(json!({ "dropoff_address": "Sea Breeze" }))
        .await
        .assert_invalid(&["pickup_address"]);
    app.put("/my-booking")
        .with_cookies_from(&opened)
        .json(json!({ "pickup_address": "Terminal 2", "dropoff_address": "Sea Breeze", "flight_number": "PR 1" }))
        .await
        .assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(
        booking.pickup_address.as_deref().map(String::as_str),
        Some("Terminal 2")
    );
    let alerts = garage.mail.queued::<StaffAlert>();
    let told = alerts.last().unwrap().html().unwrap();
    assert!(told.contains("Tell the driver") && !told.contains("Terminal 2"));

    Ok(())
}

#[laravel::test]
async fn another_companys_rides_stay_there(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    let other = isla_verde("ben@example.com").await?;
    let theirs = &other.ride;

    garage
        .send(
            &app,
            "POST",
            "/ride-bookings".to_owned(),
            json!({
                "ride_id": theirs.id,
                "day": "2027-02-01",
                "time": "10:00",
                "guests": 1,
                "source": "phone",
                "last_name": "Reyes",
                "contact_number": "+63 917 555 0102",
                "status": "held",
            }),
        )
        .await
        .assert_invalid(&["ride_id"]);
    let mut form = garage.ride_form();
    form["vehicle_ids"] = json!([other.vehicle.id]);
    garage
        .send(&app, "POST", "/rides".to_owned(), form)
        .await
        .assert_invalid(&["vehicle_ids"]);
    app.get("/vans").await.assert_dont_see("Isla Verde");

    Ok(())
}

#[laravel::test]
async fn a_seat_on_a_ride_counts_like_any_other(app: Application) -> laravel::Result<()> {
    let garage = garage(&app).await?;
    garage
        .book(&app, THERE, date(2027, 2, 1), "10:00", "maya@example.com", 3)
        .await
        .assert_redirect_to("/booked");
    let booking = latest_booking().await?;
    assert_eq!(seats::taken_on(&booking.departure).await?.total(), 3);
    assert!(boats::is_still_theirs(&booking.departure).await?);

    Ok(())
}
