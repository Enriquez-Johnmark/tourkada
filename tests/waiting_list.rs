use app::jobs::OfferFreeSeats;
use app::mail::SeatsFree;
use app::models::{AuditLog, Booking, Departure, DepartureStatus, Guest, TourPackage, User, WaitingListEntry};
use app::testing::red_carabao;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};
use serde_json::json;

struct Trip {
    departure: Departure,
    /// Each has a seat, which fills the trip.
    guests: Vec<Guest>,
}

/// A trip in two months whose 4 seats are all taken.
async fn full_trip(app: &Application) -> laravel::Result<Trip> {
    let mut company = red_carabao().await?;
    update!(company {
        takes_online_bookings: true
    })
    .await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: TourPackage::factory().published(),
        departs_on: date(2027, 3, 1),
        decision_on: date(2027, 2, 20),
        capacity: 4,
        min_pax: 1,
    })
    .await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    let guests = Guest::factory()
        .confirmed()
        .for_(Guest::booking, &booking)
        .count(4)
        .create()
        .await?;

    Ok(Trip { departure, guests })
}

impl Trip {
    async fn ask(&self, app: &Application, email: &str, guests: i32) -> TestResponse {
        app.post(format!("/waiting-list/{}", self.departure.id))
            .json(json!({ "email": email, "guests": guests }))
            .await
    }

    async fn free(&mut self, seats: usize) -> laravel::Result<()> {
        for mut guest in self.guests.drain(..seats) {
            update!(guest {
                cancelled_at: laravel::now(),
                cancellation_fee_centavos: 0,
                cancellation_reason: "Ill"
            })
            .await?;
        }

        Ok(())
    }
}

async fn offer(app: &Application) {
    app.job(OfferFreeSeats).await.assert_succeeded();
}

fn told(mail: &MailFake) -> Vec<String> {
    mail.queued::<SeatsFree>()
        .iter()
        .flat_map(|sent| {
            sent.to()
                .iter()
                .map(|address| address.email().to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

#[laravel::test]
async fn free_seats_are_offered_in_the_order_people_asked(app: Application) -> laravel::Result<()> {
    let mut trip = full_trip(&app).await?;
    let mail = mail::fake();

    for (email, guests) in [
        ("Family@example.com", 3),
        ("couple@example.com", 2),
        ("late@example.com", 1),
    ] {
        trip.ask(&app, email, guests).await.assert_redirect();
        app.travel(1.minutes());
    }

    offer(&app).await;
    assert!(told(&mail).is_empty(), "the trip is still full");

    // Two seats are too few for the family, who keeps its place...
    trip.free(2).await?;
    offer(&app).await;
    offer(&app).await;
    assert_eq!(told(&mail), ["couple@example.com"]);

    // Waiting holds nothing, so anyone can still take these two...
    app.get(format!(
        "/tours/{}",
        trip.departure.tour_package().first_or_fail().await?.slug
    ))
    .await
    .assert_inertia()
    .equals("dates.0.seats_left", 2);

    // The couple had a day to book, so whoever is next hears about the same seats...
    app.travel(25.hours());
    offer(&app).await;
    assert_eq!(told(&mail), ["couple@example.com", "late@example.com"]);

    app.travel(25.hours());
    trip.free(1).await?;
    offer(&app).await;
    assert_eq!(told(&mail).last().unwrap(), "family@example.com");

    let history = format!("{:?}", AuditLog::query().get().await?);
    assert!(!history.contains("@example.com"), "addresses stay out of the audit log");

    Ok(())
}

#[laravel::test]
async fn someone_who_booked_waits_no_more(app: Application) -> laravel::Result<()> {
    let mut trip = full_trip(&app).await?;
    let _mail = mail::fake();
    trip.ask(&app, "couple@example.com", 1).await.assert_redirect();
    trip.free(1).await?;

    let manager = User::factory().create().await?;
    app.post(format!("/departures/{}/bookings", trip.departure.id))
        .acting_as(&manager)
        .json(json!({
            "source": "phone",
            "status": "held",
            "seats": [{ "rate_name": null, "count": 1 }],
            "last_name": "Cruz",
            "email": "Couple@example.com",
        }))
        .await
        .assert_redirect();
    assert_eq!(WaitingListEntry::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn asking_again_keeps_a_place_until_it_was_used(app: Application) -> laravel::Result<()> {
    let mut trip = full_trip(&app).await?;
    let mail = mail::fake();
    trip.ask(&app, "a@example.com", 1).await.assert_redirect();
    app.travel(1.minutes());
    trip.ask(&app, "b@example.com", 1).await.assert_redirect();
    app.travel(1.minutes());
    trip.ask(&app, "A@example.com", 1).await.assert_redirect();
    assert_eq!(WaitingListEntry::query().count().await?, 2);

    trip.free(1).await?;
    offer(&app).await;
    assert_eq!(told(&mail), ["a@example.com"]);

    // Somebody else was faster, so they ask again and wait behind the other one...
    let booking = create!(Booking::factory() { departure: &trip.departure }).await?;
    trip.guests
        .push(create!(Guest::factory().confirmed() { booking: &booking }).await?);
    trip.ask(&app, "a@example.com", 1).await.assert_redirect();
    trip.guests.rotate_right(1);
    trip.free(1).await?;
    offer(&app).await;
    assert_eq!(told(&mail), ["a@example.com", "b@example.com"]);

    Ok(())
}

#[laravel::test]
async fn a_waiting_list_opens_only_for_what_the_site_shows(app: Application) -> laravel::Result<()> {
    let mut trip = full_trip(&app).await?;
    let path = format!("/waiting-list/{}", trip.departure.id);
    app.get(&path)
        .await
        .assert_inertia()
        .component("public/WaitingList")
        .equals("date.availability", "full");

    trip.ask(&app, "a@example.com", 5).await.assert_invalid(&["guests"]);
    trip.free(2).await?;
    trip.ask(&app, "a@example.com", 2).await.assert_invalid(&["guests"]);
    app.post(&path)
        .json(json!({ "email": "a@example.com", "guests": 3, "website": "spam" }))
        .await
        .assert_invalid(&["email"]);

    let draft = Departure::factory().create().await?;
    app.get(format!("/waiting-list/{}", draft.id)).await.assert_not_found();
    app.post(format!("/waiting-list/{}", draft.id))
        .json(json!({ "email": "a@example.com", "guests": 1 }))
        .await
        .assert_not_found();

    for round in 0..12 {
        trip.ask(&app, &format!("p{round}@example.com"), 4).await;
    }

    assert_eq!(
        WaitingListEntry::query().count().await?,
        8,
        "one connection can ask 10 times an hour, and the first 2 were refused"
    );

    Ok(())
}

#[laravel::test]
async fn the_office_sees_the_list_and_nobody_stays_on_it_for_ever(app: Application) -> laravel::Result<()> {
    let trip = full_trip(&app).await?;
    let manager = User::factory().create().await?;
    trip.ask(&app, "a@example.com", 1).await.assert_redirect();
    trip.ask(&app, "b@example.com", 2).await.assert_redirect();

    let mut id = 0;
    app.get(format!("/departures/{}/guests", trip.departure.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("waiting", 2)
        .equals("waiting.0.email", "a@example.com")
        .satisfies("waiting.0.id", |found: u64| {
            id = found;
            true
        });
    app.delete(format!("/waiting-list-entries/{id}"))
        .acting_as(&manager)
        .await
        .assert_redirect();
    assert_eq!(WaitingListEntry::query().count().await?, 1);

    app.travel_to("2027-03-01T17:00:00Z".parse::<Timestamp>()?);
    offer(&app).await;
    assert_eq!(WaitingListEntry::query().count().await?, 0, "the trip has left");

    Ok(())
}
