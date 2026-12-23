use app::actions::{date_changes, move_requests};
use app::models::{Booking, Conversation, Departure, DepartureStatus, TourPackage, TripRequest, User};
use app::testing::{isla_verde, red_carabao};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::queue::{self, QueueFake};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::{Value, json};

struct Site {
    manager: User,
    package: TourPackage,
    /// Anyone can book this one.
    open: Departure,
    _mail: MailFake,
    _queue: QueueFake,
}

/// It is 1 January 2027, at 9 in the morning in the Philippines.
async fn site(app: &Application) -> laravel::Result<Site> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        takes_online_bookings: true,
        takes_private_trips: true,
        contact_email: "office@red-carabao.test",
        booking_terms: "Bring a valid ID.",
        cancellation_policy: "Tell us early.",
    })
    .await?;
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
        base_price_centavos: 350_000,
    })
    .await?;

    Ok(Site {
        manager: User::factory().create().await?,
        open: create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &package,
            departs_on: date(2027, 2, 1),
            decision_on: date(2027, 1, 25),
        })
        .await?,
        package,
        _mail: mail::fake(),
        _queue: queue::fake(),
    })
}

impl Site {
    fn plan(&self, changes: Value) -> Value {
        let mut form = json!({
            "tour_package_id": self.package.id,
            "departs_on": "2027-02-10",
            "departure_time": "08:00",
            "min_pax": 1,
            "capacity": 14,
            "decision_on": "2027-02-10",
            "own_price_centavos": 300_000,
            "is_private": true,
        });
        form.as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());

        form
    }

    /// A trip for one group of 14, and what its link has after the site's address.
    async fn private_trip(&self, app: &Application) -> laravel::Result<(Departure, String)> {
        app.post("/departures")
            .json(self.plan(json!({})))
            .acting_as(&self.manager)
            .await
            .assert_redirect();
        let departure = Departure::query()
            .filter(Departure::is_private.eq(true))
            .first_or_fail()
            .await?;
        app.post(format!("/departures/{}/publication", departure.id))
            .acting_as(&self.manager)
            .await
            .assert_redirect();
        let mut link = String::new();
        app.get(format!("/departures/{}/edit", departure.id))
            .acting_as(&self.manager)
            .await
            .assert_inertia()
            .satisfies("private_link", |shown: String| {
                link = shown[shown.find("/book/").unwrap()..].to_owned();
                true
            });

        Ok((departure, link))
    }
}

fn request(changes: Value) -> Value {
    let mut form = json!({
        "tour_package_id": null,
        "day": "2027-03-15",
        "guests": 14,
        "name": "Joel Reyes",
        "email": "joel@example.com",
        "phone": "+63 917 555 0102",
        "text": "A family reunion.",
    });
    form.as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());

    form
}

#[laravel::test]
async fn a_private_trip_starts_as_a_message(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let other = isla_verde("someone@example.com").await?;

    app.get("/private-trips?trip=bohol-day-tour")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("chosen", site.package.id);
    app.post("/private-trips")
        .json(request(json!({ "tour_package_id": site.package.id })))
        .await
        .assert_redirect();

    let asked = Conversation::query()
        .filter(Conversation::email.eq("joel@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(asked.subject, "Private trip for 14 guests: Bohol Day Tour");
    assert_eq!(
        asked.trip_request.as_deref(),
        Some(&TripRequest {
            tour_package_id: Some(site.package.id),
            day: Some(date(2027, 3, 15)),
            guests: 14,
        })
    );
    app.get(format!("/messages/{}", asked.id))
        .acting_as(&site.manager)
        .await
        .assert_see("Phone: +63 917 555 0102")
        .assert_see("A family reunion.");
    app.get(format!("/departures/create?conversation={}", asked.id))
        .acting_as(&site.manager)
        .await
        .assert_inertia()
        .equals("wish.guests", 14)
        .equals("wish.day", "2027-03-15");

    for (changes, field) in [
        (json!({ "tour_package_id": other.package.id }), "tour_package_id"),
        (json!({ "day": "2026-12-31" }), "day"),
        (json!({ "guests": 0 }), "guests"),
        (json!({ "email": "joel" }), "email"),
        (json!({ "website": "https://example.com" }), "text"),
    ] {
        app.post("/private-trips")
            .json(request(changes))
            .await
            .assert_invalid(&[field]);
    }
    let requests = Conversation::query().filter(Conversation::trip_request.is_not_null());
    assert_eq!(requests.count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_company_without_private_trips_has_no_form(app: Application) -> laravel::Result<()> {
    let mut company = red_carabao().await?;
    app.get("/private-trips").await.assert_not_found();
    app.post("/private-trips")
        .json(request(json!({})))
        .await
        .assert_not_found();
    app.get("/sitemap.xml").await.assert_dont_see("/private-trips");

    update!(company {
        takes_private_trips: true
    })
    .await?;
    app.get("/private-trips").await.assert_ok();
    app.get("/sitemap.xml").await.assert_see("/private-trips");

    Ok(())
}

#[laravel::test]
async fn only_people_with_the_link_learn_of_a_private_trip(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let (trip, link) = site.private_trip(&app).await?;
    let address = format!("/book/{}", trip.id);

    app.get(&link).await.assert_ok();
    for guess in [
        address.clone(),
        format!("{address}?private="),
        format!("{address}?private=ABCD"),
    ] {
        app.get(&guess).await.assert_not_found();
        app.post(&guess)
            .json(json!({
                "guests": [{
                    "first_name": "Joel", "last_name": "Reyes", "birthday": "1990-05-04", "nationality": "PH",
                    "address": "12 Mabini Street", "email": "joel@example.com", "contact_number": "+63 917 555 0101",
                    "rate_name": null,
                }],
                "emergency_contact_name": "A", "emergency_contact_number": "+63 917 555 0144",
                "accepts_terms": true, "offer": "x", "total_centavos": 1,
            }))
            .await
            .assert_not_found();
    }
    app.get(format!("/waiting-list/{}", trip.id)).await.assert_not_found();
    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .equals("dates.0.id", site.open.id)
        .missing("dates.1");
    // Its price doesn't show either...
    app.get("/")
        .await
        .assert_inertia()
        .equals("tours.0.price_centavos", 350_000)
        .equals("tours.0.has_other_prices", false);

    let agent = User::factory().agent().create().await?;
    app.get("/bookings/create?from=2027-02-01")
        .acting_as(&site.manager)
        .await
        .assert_inertia()
        .has("departures.data.1");
    app.get("/agent/bookings/create?from=2027-02-01")
        .acting_as(&agent)
        .await
        .assert_inertia()
        .has("departures.data.0")
        .missing("departures.data.1");
    app.get(format!("/agent/departures/{}/bookings/create", trip.id))
        .acting_as(&agent)
        .await
        .assert_not_found();

    let booking = create!(Booking::factory() { departure: &site.open }).await?;
    let booking = Booking::query()
        .with(Booking::guests)
        .filter(Booking::id.eq(booking.id))
        .first_or_fail()
        .await?;
    assert_eq!(date_changes::other_dates(&site.open, None, 1).await?.len(), 1);
    assert!(move_requests::choices(&booking, &site.open).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_group_books_every_seat_of_its_own_trip(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let (_, link) = site.private_trip(&app).await?;
    let mut offer = String::new();
    app.get(&link)
        .await
        .assert_inertia()
        .equals("max_guests", 14)
        .equals("rates.0.price_centavos", 300_000)
        .satisfies("offer", |shown: String| {
            offer = shown;
            true
        });
    let guests: Vec<Value> = (0..14)
        .map(|number| {
            json!({
                "first_name": format!("Guest {number}"), "last_name": "Reyes", "birthday": "1990-05-04",
                "nationality": "PH", "address": "12 Mabini Street", "email": "joel@example.com",
                "contact_number": "+63 917 555 0101", "rate_name": null,
            })
        })
        .collect();

    app.post(&link)
        .json(json!({
            "guests": guests,
            "emergency_contact_name": "Rosa Reyes",
            "emergency_contact_number": "+63 917 555 0144",
            "accepts_terms": true,
            "offer": offer,
            "total_centavos": 14 * 300_000,
        }))
        .await
        .assert_redirect();
    let booking = Booking::query().with(Booking::guests).first_or_fail().await?;
    assert_eq!(booking.guests.len(), 14);

    Ok(())
}

#[laravel::test]
async fn a_trip_stays_private_or_open_once_it_is_scheduled(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let (trip, link) = site.private_trip(&app).await?;
    let address = format!("/departures/{}", trip.id);

    app.put(&address)
        .json(site.plan(json!({ "is_private": false })))
        .acting_as(&site.manager)
        .await
        .assert_invalid(&["status"]);
    // The link that the group has must keep working...
    app.put(&address)
        .json(site.plan(json!({ "capacity": 16 })))
        .acting_as(&site.manager)
        .await
        .assert_redirect();
    app.get(&link).await.assert_ok();

    Ok(())
}
