use app::models::{
    AuditAction, AuditLog, Booking, BookingSource, Company, Departure, DepartureStatus, ExtraRate, Guest, SeatState,
    TourPackage, User,
};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines.
struct Office {
    company: Company,
    manager: User,
    package: TourPackage,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    let company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    Ok(Office {
        company,
        manager: create!(User::factory() { name: "Marco" }).await?,
        package: create!(TourPackage::factory().published() {
            title: "Bohol Day Tour",
            slug: "bohol-day-tour",
            base_price_centavos: 250_000,
            extra_rates: vec![ExtraRate { name: "Child".to_owned(), price_centavos: 150_000 }],
            booking_cutoff_hours: 24,
        })
        .await?,
    })
}

impl Office {
    async fn trip(&self, day: Date, capacity: i32) -> laravel::Result<Departure> {
        create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &self.package,
            departs_on: day,
            decision_on: day,
            capacity: capacity,
            min_pax: 1,
        })
        .await
    }

    async fn book(&self, app: &Application, trip: &Departure, changes: Value) -> TestResponse {
        let mut form = json!({
            "source": "phone",
            "seats": [{ "rate_name": null, "count": 1 }],
            "last_name": "Reyes",
            "contact_number": "+63 917 555 0101",
            "status": "held",
        });

        for (field, value) in changes.as_object().unwrap() {
            form[field] = value.clone();
        }

        app.post(format!("/departures/{}/bookings", trip.id))
            .json(form)
            .acting_as(&self.manager)
            .await
    }

    async fn booking(&self, app: &Application, trip: &Departure, changes: Value) -> laravel::Result<Booking> {
        self.book(app, trip, changes)
            .await
            .assert_redirect_contains("/bookings/");

        latest_booking().await
    }

    async fn post(&self, app: &Application, path: String, form: Value) -> TestResponse {
        app.post(path).json(form).acting_as(&self.manager).await
    }

    async fn put(&self, app: &Application, path: String, form: Value) -> TestResponse {
        app.put(path).json(form).acting_as(&self.manager).await
    }
}

async fn latest_booking() -> laravel::Result<Booking> {
    Booking::query()
        .with(Booking::guests)
        .order_by(Booking::id.desc())
        .first_or_fail()
        .await
}

async fn reload(booking: &Booking) -> laravel::Result<Booking> {
    Booking::query()
        .with(Booking::guests)
        .filter(Booking::id.eq(booking.id))
        .first_or_fail()
        .await
}

fn states(booking: &Booking) -> Vec<SeatState> {
    let now = laravel::now().timestamp();
    let mut guests: Vec<&Guest> = booking.guests.iter().collect();
    guests.sort_by_key(|guest| guest.id);

    guests.into_iter().map(|guest| guest.state_at(now)).collect()
}

async fn last_entry() -> laravel::Result<AuditLog> {
    AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await
}

#[laravel::test]
async fn a_manager_takes_a_booking_with_its_price_and_terms(app: Application) -> laravel::Result<()> {
    let mut office = office(&app).await?;
    update!(office.company { booking_terms: "Bring a hat.", cancellation_policy: "Ask us." }).await?;
    let trip = office.trip(date(2027, 2, 1), 12).await?;

    let booking = office
        .booking(
            &app,
            &trip,
            json!({
                "source": "social_media",
                "seats": [{ "rate_name": null, "count": 2 }, { "rate_name": "Child", "count": 1 }],
                "first_name": "Ana",
            }),
        )
        .await?;

    let mut guests: Vec<&Guest> = booking.guests.iter().collect();
    guests.sort_by_key(|guest| guest.id);
    let prices: Vec<i64> = guests.iter().map(|guest| guest.price_centavos).collect();
    assert_eq!(prices, [250_000, 250_000, 150_000]);
    assert_eq!(guests[0].name().as_deref(), Some("Ana Reyes"));
    assert!(guests[0].is_lead && !guests[1].is_lead);
    assert_eq!(booking.source, BookingSource::SocialMedia);
    assert_eq!(booking.created_by, Some(office.manager.id));

    // Held for 24 hours, since nobody set a deadline...
    assert_eq!(booking.state(), SeatState::Held);
    assert_eq!(guests[0].held_until, Some("2027-01-02T01:00:00Z".parse()?));

    // Later changes to the package and the company leave the booking as it was sold...
    update!(office.package { base_price_centavos: 999_900 }).await?;
    update!(office.company { booking_terms: "New terms", cancellation_policy: "New policy" }).await?;
    office
        .post(
            &app,
            format!("/bookings/{}/guests", booking.id),
            json!({ "status": "held" }),
        )
        .await
        .assert_redirect();

    let booking = reload(&booking).await?;
    assert_eq!(
        booking.guests.iter().map(|guest| guest.price_centavos).max(),
        Some(250_000)
    );
    assert_eq!(booking.booking_terms.as_deref(), Some("Bring a hat."));
    assert_eq!(booking.cancellation_policy.as_deref(), Some("Ask us."));

    Ok(())
}

#[laravel::test]
async fn references_say_nothing_about_each_other(_app: Application) {
    let references: Vec<String> = (0..500).map(|_| Booking::new_reference()).collect();
    let distinct: std::collections::BTreeSet<_> = references.iter().collect();
    assert_eq!(distinct.len(), references.len());

    for reference in &references {
        assert_eq!(reference.len(), 8);
        assert!(
            !reference.contains(['0', 'O', '1', 'I', 'L']),
            "{reference} is easy to misread"
        );
    }

    // A counter or a clock would leave some position the same every time...
    for position in 0..8 {
        let letters: std::collections::BTreeSet<_> = references
            .iter()
            .filter_map(|reference| reference.chars().nth(position))
            .collect();
        assert!(letters.len() > 20, "position {position} hardly changes");
    }
}

#[laravel::test]
async fn a_guest_may_have_one_name_and_details_from_any_country(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 12).await?;
    let booking = office.booking(&app, &trip, json!({ "last_name": "Suharto" })).await?;
    let guest = booking.guests[0].clone();
    let path = format!("/bookings/{}/guests/{}", booking.id, guest.id);
    let details = json!({
        "last_name": "Suharto",
        "birthday": "1990-05-04",
        "nationality": "ID",
        "address": "Jl. Sabang No. 5, RT.1/RW.2\nJakarta 10340, Indonesia",
        "contact_number": "(021) 3193-0123",
        "whatsapp_number": "+62 812-3456-789",
        "email": "SUHARTO@example.com",
    });

    office.put(&app, path.clone(), details.clone()).await.assert_redirect();

    let saved = Guest::find_or_fail(guest.id).await?;
    assert_eq!(saved.name().as_deref(), Some("Suharto"));
    assert_eq!(saved.nationality.as_deref(), Some("ID"));
    assert_eq!(saved.email.as_deref(), Some("suharto@example.com"));

    for (field, value) in [
        ("nationality", json!("XX")),
        ("contact_number", json!("12ab")),
        ("whatsapp_number", json!("none")),
        ("birthday", json!("2027-01-02")),
        ("birthday", json!("1890-01-02")),
        ("last_name", json!(null)),
        ("email", json!("nobody")),
    ] {
        let mut wrong = details.clone();
        wrong[field] = value;
        office.put(&app, path.clone(), wrong).await.assert_invalid(&[field]);
    }

    // The lead guest is the one the company reaches...
    let unreachable = json!({ "last_name": "Suharto" });
    office.put(&app, path, unreachable).await.assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn personal_details_stay_out_of_the_history(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 12).await?;
    let booking = office
        .booking(
            &app,
            &trip,
            json!({ "contact_number": "+63 917 555 0199", "email": "secret@example.com" }),
        )
        .await?;
    let guest = &booking.guests[0];

    office
        .put(
            &app,
            format!("/bookings/{}/guests/{}", booking.id, guest.id),
            json!({
                "first_name": "Ana",
                "last_name": "Reyes",
                "birthday": "1990-05-04",
                "address": "12 Mabini Street",
                "nationality": "PH",
                "email": "other-secret@example.com",
                "contact_number": "+63 917 555 0188",
                "whatsapp_number": "+63 917 555 0177",
            }),
        )
        .await
        .assert_redirect();
    office
        .put(
            &app,
            format!("/bookings/{}", booking.id),
            json!({
                "source": "phone",
                "emergency_contact_name": "Lola Nena",
                "emergency_contact_number": "+63 917 555 0166",
                "guest_request": "Allergic to shrimp",
                "office_note": "Owes us from last year",
            }),
        )
        .await
        .assert_redirect();

    let saved = reload(&booking).await?;
    assert_eq!(
        saved.emergency_contact_name.as_deref().map(String::as_str),
        Some("Lola Nena")
    );
    assert_eq!(
        (
            saved.guest_request.as_deref().map(String::as_str),
            saved.office_note.as_deref().map(String::as_str)
        ),
        (Some("Allergic to shrimp"), Some("Owes us from last year"))
    );

    let entries = AuditLog::query().order_by(AuditLog::id.asc()).get().await?;
    let history = serde_json::to_string(&entries)?;

    for secret in [
        "secret@", "555 01", "1990", "Mabini", "Nena", "\"PH\"", "shrimp", "Owes",
    ] {
        assert!(!history.contains(secret), "{secret} is in the history: {history}");
    }

    for changed in ["whatsapp_number", "emergency_contact", "guest_request", "office_note"] {
        assert!(history.contains(changed), "{changed} isn't in the history");
    }

    assert!(history.contains("Ana Reyes"));

    Ok(())
}

#[laravel::test]
async fn a_full_departure_takes_no_more_guests(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 3).await?;
    let two = json!([{ "rate_name": null, "count": 2 }]);
    office
        .booking(&app, &trip, json!({ "seats": two, "status": "confirmed" }))
        .await?;

    office
        .book(&app, &trip, json!({ "seats": two }))
        .await
        .assert_invalid(&["seats"]);
    office.booking(&app, &trip, json!({})).await?;
    office.book(&app, &trip, json!({})).await.assert_invalid(&["seats"]);
    app.assert_database_count("bookings", 2).await;

    // The same trip on another day has seats of its own...
    let next = office.trip(date(2027, 2, 2), 3).await?;
    office.booking(&app, &next, json!({ "seats": two })).await?;

    // The capacity can't drop below the seats that are taken...
    let form = json!({
        "tour_package_id": office.package.id,
        "departs_on": "2027-02-01",
        "departure_time": "08:00",
        "min_pax": 1,
        "capacity": 2,
        "decision_on": "2027-01-25",
    });
    office
        .put(&app, format!("/departures/{}", trip.id), form)
        .await
        .assert_invalid(&["capacity"]);

    Ok(())
}

#[laravel::test]
async fn a_hold_that_ran_out_frees_its_seats_at_once(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 1).await?;
    let first = office.booking(&app, &trip, json!({ "last_name": "First" })).await?;

    app.travel((24 * 3600 - 1).seconds());
    office.book(&app, &trip, json!({})).await.assert_invalid(&["seats"]);

    // Nothing cleans up here. The hold just stops counting...
    app.travel(1.second());
    assert_eq!(reload(&first).await?.state(), SeatState::Expired);
    let second = office.booking(&app, &trip, json!({ "last_name": "Second" })).await?;

    // The first one can't be confirmed or held again while someone else has the seat...
    let confirm = format!("/bookings/{}/confirmation", first.id);
    office
        .post(&app, confirm.clone(), json!({}))
        .await
        .assert_invalid(&["seats"]);
    office
        .put(
            &app,
            format!("/bookings/{}/hold", first.id),
            json!({ "hold_until": "2027-01-05T09:00" }),
        )
        .await
        .assert_invalid(&["seats"]);
    assert_eq!(reload(&first).await?.state(), SeatState::Expired);

    office
        .post(
            &app,
            format!("/bookings/{}/cancellation", second.id),
            json!({ "asked_on": "2027-01-02", "reason": "Sick" }),
        )
        .await
        .assert_redirect();
    office.post(&app, confirm, json!({})).await.assert_redirect();
    assert_eq!(reload(&first).await?.state(), SeatState::Confirmed);

    Ok(())
}

#[laravel::test]
async fn a_hold_ends_at_the_deadline_or_the_booking_cutoff(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    // Leaves on 3 January at 08:00, so guests can book until 2 January at 08:00...
    let trip = office.trip(date(2027, 1, 3), 12).await?;
    let held_until = async |booking: &Booking| reload(booking).await.map(|booking| booking.guests[0].held_until);

    let booking = office
        .booking(&app, &trip, json!({ "hold_until": "2027-01-01T18:00" }))
        .await?;
    assert_eq!(held_until(&booking).await?, Some("2027-01-01T10:00:00Z".parse()?));

    let cutoff: Timestamp = "2027-01-02T00:00:00Z".parse()?;
    let booking = office.booking(&app, &trip, json!({})).await?;
    assert_eq!(held_until(&booking).await?, Some(cutoff));

    office
        .put(
            &app,
            format!("/bookings/{}/hold", booking.id),
            json!({ "hold_until": "2027-01-02T20:00" }),
        )
        .await
        .assert_redirect();
    assert_eq!(held_until(&booking).await?, Some(cutoff));

    office
        .book(&app, &trip, json!({ "hold_until": "2027-01-01T08:59" }))
        .await
        .assert_invalid(&["hold_until"]);

    // After the cutoff a Manager can still sell a seat, but only for certain...
    app.travel_to(cutoff);
    office
        .book(&app, &trip, json!({}))
        .await
        .assert_invalid(&["hold_until"]);
    office.booking(&app, &trip, json!({ "status": "confirmed" })).await?;

    // Nothing is sold once the trip has left...
    app.travel_to("2027-01-03T00:00:00Z".parse::<Timestamp>()?);
    office
        .book(&app, &trip, json!({ "status": "confirmed" }))
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn going_over_capacity_needs_a_reason_that_is_kept(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 1).await?;
    office
        .booking(
            &app,
            &trip,
            json!({ "status": "confirmed", "over_capacity_reason": "Not needed" }),
        )
        .await?;
    assert_eq!(latest_booking().await?.over_capacity_reason, None);

    office
        .book(&app, &trip, json!({ "status": "confirmed" }))
        .await
        .assert_invalid(&["seats"]);
    let booking = office
        .booking(
            &app,
            &trip,
            json!({ "status": "confirmed", "over_capacity_reason": "A bigger van" }),
        )
        .await?;
    assert_eq!(booking.over_capacity_reason.as_deref(), Some("A bigger van"));
    assert_eq!(
        last_entry().await?.after.unwrap()["over_capacity_reason"],
        "A bigger van"
    );

    app.get(format!("/departures/{}/edit", trip.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("departure.capacity", 1)
        .equals("seats.confirmed", 2);

    // Confirming someone who already holds a seat takes no seat, even when the trip is over capacity...
    let held = create!(Booking::factory() { departure: &trip }).await?;
    Guest::factory().lead().for_(Guest::booking, &held).create().await?;
    office
        .post(&app, format!("/bookings/{}/confirmation", held.id), json!({}))
        .await
        .assert_redirect();
    assert_eq!(reload(&held).await?.state(), SeatState::Confirmed);

    Ok(())
}

#[laravel::test]
async fn bookings_are_only_for_departures_on_sale(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;

    for status in [
        DepartureStatus::Draft,
        DepartureStatus::Completed,
        DepartureStatus::Cancelled,
        DepartureStatus::Moved,
    ] {
        let trip = create!(Departure::factory().status(status) { tour_package: &office.package }).await?;
        office.book(&app, &trip, json!({})).await.assert_invalid(&["status"]);
    }

    let trip = office.trip(date(2027, 2, 1), 12).await?;

    for (field, value) in [
        ("last_name", json!("")),
        ("source", json!("carrier_pigeon")),
        ("status", json!("expired")),
        ("contact_number", json!("ask later")),
    ] {
        office
            .book(&app, &trip, json!({ field: value }))
            .await
            .assert_invalid(&[field]);
    }

    office
        .book(&app, &trip, json!({ "contact_number": null }))
        .await
        .assert_invalid(&["email"]);
    office
        .book(&app, &trip, json!({ "seats": [] }))
        .await
        .assert_invalid(&["seats"]);
    office
        .book(&app, &trip, json!({ "seats": [{ "rate_name": "Free", "count": 1 }] }))
        .await
        .assert_invalid(&["seats"]);
    app.assert_database_count("bookings", 0).await;

    Ok(())
}

#[laravel::test]
async fn cancelling_some_guests_leaves_the_rest_alone(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 3).await?;
    let booking = office
        .booking(
            &app,
            &trip,
            json!({ "status": "confirmed", "seats": [{ "rate_name": null, "count": 3 }] }),
        )
        .await?;
    let mut guests: Vec<Guest> = booking.guests.iter().cloned().collect();
    guests.sort_by_key(|guest| guest.id);
    let cancel = |guest: &Guest| format!("/bookings/{}/guests/{}/cancellation", booking.id, guest.id);
    let reason = json!({ "asked_on": "2027-01-01", "reason": "Sick" });

    office
        .post(&app, cancel(&guests[1]), json!({}))
        .await
        .assert_invalid(&["reason"]);
    office
        .post(&app, cancel(&guests[0]), reason.clone())
        .await
        .assert_invalid(&["status"]);
    office
        .post(&app, cancel(&guests[1]), reason.clone())
        .await
        .assert_redirect();
    office
        .post(&app, cancel(&guests[1]), reason.clone())
        .await
        .assert_invalid(&["status"]);

    let after = reload(&booking).await?;
    assert_eq!(
        states(&after),
        [SeatState::Confirmed, SeatState::Cancelled, SeatState::Confirmed]
    );
    assert_eq!(after.state(), SeatState::Confirmed);
    assert_eq!(last_entry().await?.action, AuditAction::GuestCancelled);

    // The seat can be sold again at once...
    let other = office.booking(&app, &trip, json!({})).await?;

    // A guest of another booking isn't found here...
    office
        .post(
            &app,
            format!("/bookings/{}/guests/{}/cancellation", booking.id, other.guests[0].id),
            reason.clone(),
        )
        .await
        .assert_not_found();

    office
        .post(&app, format!("/bookings/{}/cancellation", booking.id), reason.clone())
        .await
        .assert_redirect();
    assert_eq!(reload(&booking).await?.state(), SeatState::Cancelled);
    assert_eq!(reload(&other).await?.state(), SeatState::Held);

    // Nothing brings a cancelled booking back...
    office
        .post(&app, format!("/bookings/{}/confirmation", booking.id), json!({}))
        .await
        .assert_invalid(&["status"]);
    office
        .post(
            &app,
            format!("/bookings/{}/guests", booking.id),
            json!({ "status": "held" }),
        )
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn the_lead_guest_can_change_to_someone_who_can_be_reached(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 3).await?;
    let booking = office
        .booking(&app, &trip, json!({ "seats": [{ "rate_name": null, "count": 2 }] }))
        .await?;
    let second = booking.guests.iter().find(|guest| !guest.is_lead).unwrap().clone();
    let path = format!("/bookings/{}/guests/{}", booking.id, second.id);

    office
        .put(&app, format!("{path}/lead"), json!({}))
        .await
        .assert_invalid(&["status"]);
    office
        .put(
            &app,
            path.clone(),
            json!({ "last_name": "Santos", "email": "santos@example.com" }),
        )
        .await
        .assert_redirect();
    office
        .put(&app, format!("{path}/lead"), json!({}))
        .await
        .assert_redirect();

    let leads: Vec<u64> = reload(&booking)
        .await?
        .guests
        .iter()
        .filter(|guest| guest.is_lead)
        .map(|guest| guest.id)
        .collect();
    assert_eq!(leads, [second.id]);

    let entry = last_entry().await?;
    assert_eq!(entry.before.unwrap()["lead_guest"], "Reyes");
    assert_eq!(entry.after.unwrap()["lead_guest"], "Santos");

    Ok(())
}

#[laravel::test]
async fn the_history_shows_who_did_what(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 3).await?;
    let booking = office.booking(&app, &trip, json!({})).await?;
    let guest = &booking.guests[0];
    let mut child = json!({ "last_name": "Reyes", "contact_number": "+63 917 555 0101", "rate_name": "Child" });
    let path = format!("/bookings/{}/guests/{}", booking.id, guest.id);

    office.put(&app, path.clone(), child.clone()).await.assert_redirect();
    office
        .post(&app, format!("/bookings/{}/confirmation", booking.id), json!({}))
        .await
        .assert_redirect();

    // Saving without a change adds nothing...
    office.put(&app, path.clone(), child.clone()).await.assert_redirect();

    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .component("bookings/Show")
        .equals("state", "confirmed")
        .has_count("history", 3)
        .equals("history.0.action", "booking_confirmed")
        .equals("history.0.actor_name", "Marco")
        .equals("history.1.action", "guest_updated")
        .equals("history.1.before.price_centavos", 250_000)
        .equals("history.1.after.price_centavos", 150_000)
        .missing("history.0.ip_address")
        .equals("history.2.action", "booking_created");

    child["rate_name"] = json!("Senior");
    office.put(&app, path, child).await.assert_invalid(&["rate_name"]);

    Ok(())
}

#[laravel::test]
async fn search_finds_a_booking_by_reference_name_email_or_phone(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 12).await?;
    let wanted = office
        .booking(
            &app,
            &trip,
            json!({ "first_name": "María", "last_name": "Dela Cruz", "email": "maria@example.com" }),
        )
        .await?;
    let other = office
        .booking(
            &app,
            &trip,
            json!({ "last_name": "Tan", "contact_number": "+65 6123 4567" }),
        )
        .await?;
    let found = async |search: &str| {
        let page = app
            .get(format!("/bookings?search={search}"))
            .acting_as(&office.manager)
            .await;
        let page = page.assert_inertia();
        page.component("bookings/Index");

        page
    };

    let reference = wanted.reference.to_lowercase();
    let spaced = format!("{}%20{}", &reference[..4], &reference[4..]);

    for search in [
        reference.as_str(),
        &spaced,
        "mar%C3%ADa%20dela",
        "CRUZ",
        "maria@",
        "0917%20555%200101",
        "639175550101",
    ] {
        found(search)
            .await
            .has_count("bookings.data", 1)
            .equals("bookings.data.0.id", wanted.id);
    }

    found("6123").await.has_count("bookings.data", 0);
    found("61234567").await.equals("bookings.data.0.id", other.id);
    found("%25").await.has_count("bookings.data", 0);
    found("").await.has_count("bookings.data", 2);

    Ok(())
}

#[laravel::test]
async fn the_list_shows_what_each_booking_still_is(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 1), 12).await?;
    let mut expected = Vec::new();

    for (name, guests) in [
        ("held", vec![Guest::factory().lead(), Guest::factory().expired()]),
        ("confirmed", vec![Guest::factory().lead().confirmed(), Guest::factory()]),
        (
            "expired",
            vec![Guest::factory().lead().expired(), Guest::factory().cancelled()],
        ),
        ("cancelled", vec![Guest::factory().lead().cancelled()]),
    ] {
        let booking = create!(Booking::factory() { departure: &trip }).await?;

        for guest in guests {
            guest.for_(Guest::booking, &booking).create().await?;
        }

        expected.push((name, booking.id));
    }

    for (name, id) in expected {
        app.get(format!("/bookings?show={name}"))
            .acting_as(&office.manager)
            .await
            .assert_inertia()
            .has_count("bookings.data", 1)
            .equals("bookings.data.0.id", id)
            .equals("bookings.data.0.state", name);
    }

    Ok(())
}
