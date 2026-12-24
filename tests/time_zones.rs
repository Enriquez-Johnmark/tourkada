//! W6.25: a trip abroad follows the clock of where it runs.

use app::actions::tickets;
use app::mail::GuestMail;
use app::models::{Booking, Departure, Guest, TourPackage, User};
use app::testing::red_carabao;
use app::time_zones;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

async fn office(app: &Application) -> laravel::Result<User> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        takes_online_bookings: true
    })
    .await?;

    User::factory().create().await
}

async fn save(app: &Application, manager: &User, package: &TourPackage, changes: Value) -> TestResponse {
    let mut form = json!({
        "title": package.title,
        "slug": package.slug,
        "summary": "Temples and tea.",
        "itinerary": [{ "title": "Kyoto" }],
        "meeting_point": "Kyoto Station",
        "departure_time": "08:00",
        "base_price_centavos": 500_000,
        "downpayment_type": "full",
        "non_refundable_centavos": 0,
        "min_pax": 1,
        "max_pax": 12,
        "booking_cutoff_hours": 0,
        "decision_days": 0,
    });
    form.as_object_mut()
        .expect("a form")
        .extend(changes.as_object().expect("changes").clone());

    app.put(format!("/packages/{}", package.id))
        .json(form)
        .acting_as(manager)
        .await
}

#[laravel::test]
async fn a_trip_abroad_leaves_at_the_time_there(app: Application) -> laravel::Result<()> {
    let marco = office(&app).await?;
    let mail = mail::fake();
    let package = TourPackage::factory().published().create().await?;
    let departure = |time: &str| {
        json!({
            "tour_package_id": package.id,
            "departs_on": "2027-01-11",
            "departure_time": time,
            "min_pax": 1,
            "capacity": 12,
            "decision_on": "2027-01-10",
        })
    };
    app.post("/departures")
        .json(departure("08:00"))
        .acting_as(&marco)
        .await
        .assert_valid(&[]);
    let trip = Departure::query().first_or_fail().await?;
    assert_eq!(trip.leaves_at()?, "2027-01-11T00:00:00Z".parse()?);

    // The package moves to Japan, an hour ahead, and its departures go with it...
    save(&app, &marco, &package, json!({ "country": "JP" }))
        .await
        .assert_valid(&[]);
    let mut trip = Departure::find_or_fail(trip.id).await?;
    assert_eq!(trip.time_zone, "Asia/Tokyo");
    assert_eq!(trip.leaves_at()?, "2027-01-10T23:00:00Z".parse()?);
    // The site, emails and the calendar say so too...
    update!(trip {
        status: app::models::DepartureStatus::Scheduled
    })
    .await?;
    app.get(format!("/tours/{}", package.slug))
        .await
        .assert_inertia()
        .equals("tour.time_zone", "Asia/Tokyo")
        .equals("dates.0.time_zone", "Asia/Tokyo");
    let booking = create!(Booking::factory() { departure: &trip }).await?;
    create!(Guest::factory().confirmed().lead() { booking: &booking, email: "ana@example.com" }).await?;
    app.post(format!("/bookings/{}/confirmation-email", booking.id))
        .acting_as(&marco)
        .await
        .assert_redirect();
    mail.assert_sent_where::<GuestMail>(|sent| {
        sent.html()
            .unwrap_or_default()
            .contains("Monday, January 11, 2027, 8:00 AM Tokyo time")
    });
    let booking = Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .first_or_fail()
        .await?;
    assert!(tickets::calendar(&booking).await?.contains("DTSTART:20270110T230000Z"));

    // It leaves an hour before a clock in Manila says so...
    let on_sale = async || {
        app.get("/bookings/create")
            .acting_as(&marco)
            .await
            .assert_inertia()
            .prop("departures.data")
            .and_then(|trips| trips.as_array().map(Vec::len))
    };
    app.travel_to("2027-01-10T22:59:00Z".parse::<Timestamp>()?);
    assert_eq!(on_sale().await, Some(1));
    assert!(!Departure::find_or_fail(trip.id).await?.has_left()?);
    app.travel_to("2027-01-10T23:01:00Z".parse::<Timestamp>()?);
    assert_eq!(on_sale().await, Some(0));
    assert!(Departure::find_or_fail(trip.id).await?.has_left()?);

    Ok(())
}

#[laravel::test]
async fn a_country_with_several_clocks_asks_which(app: Application) -> laravel::Result<()> {
    let marco = office(&app).await?;
    let package = TourPackage::factory().published().create().await?;

    for wrong in ["", "Asia/Tokyo", "Asia/Manila"] {
        save(&app, &marco, &package, json!({ "country": "ID", "time_zone": wrong }))
            .await
            .assert_invalid(&["time_zone"]);
    }

    save(
        &app,
        &marco,
        &package,
        json!({ "country": "ID", "time_zone": "Asia/Makassar" }),
    )
    .await
    .assert_valid(&[]);
    assert_eq!(TourPackage::find_or_fail(package.id).await?.time_zone, "Asia/Makassar");

    // One clock leaves nothing to choose, whatever a browser says...
    save(
        &app,
        &marco,
        &package,
        json!({ "country": "PH", "time_zone": "Asia/Makassar" }),
    )
    .await
    .assert_valid(&[]);
    assert_eq!(TourPackage::find_or_fail(package.id).await?.time_zone, "Asia/Manila");

    Ok(())
}

#[laravel::test]
async fn a_stop_is_in_the_philippines_unless_the_trip_is_abroad(app: Application) -> laravel::Result<()> {
    let marco = office(&app).await?;
    let package = TourPackage::factory().published().create().await?;
    let kyoto = |country: &str| {
        json!({
            "country": country,
            "itinerary": [{
                "title": "Kyoto",
                "stops": [{ "name": "Kyoto", "latitude": 35.0116, "longitude": 135.7681 }],
            }],
        })
    };

    save(&app, &marco, &package, kyoto("PH"))
        .await
        .assert_invalid(&["itinerary.0.stops.0.latitude"]);
    save(&app, &marco, &package, kyoto("JP")).await.assert_valid(&[]);

    Ok(())
}

#[test]
fn every_clock_on_the_list_works() {
    for (country, zone) in time_zones::all() {
        assert!(
            time_zones::moment(zone, date(2027, 1, 11), "08:00").is_ok(),
            "{country} {zone}"
        );
    }

    assert_eq!(time_zones::name("Asia/Ho_Chi_Minh"), "Ho Chi Minh time");
    assert_eq!(time_zones::name("Asia/Manila"), "Philippine time");
}
