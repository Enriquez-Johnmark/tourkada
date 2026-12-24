use app::mail::{AddressChanged, GuestMail, OneTimeCode, StaffAlert};
use app::models::{
    AuditLog, Booking, BookingSource, CancellationRequest, CancellationRequestStatus, Departure, DepartureStatus,
    Extra, ExtraPer, ExtraRate, FeeStep, Guest, MoveRequest, MoveRequestStatus, PickupPlace, Rate, SeatState,
    TourPackage, User,
};
use app::testing::{isla_verde, red_carabao};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines. Maya Santos and her child have a
/// booking for 11 January, 10 days away, for ₱3,000.00 and ₱2,000.00. Cancelling is free until 7 days before, then costs
/// half. The package costs ₱3,500.00 now.
struct Site {
    package: TourPackage,
    trip: Departure,
    booking: Booking,
    maya: Guest,
    child: Guest,
    manager: User,
    mail: MailFake,
}

async fn site(app: &Application) -> laravel::Result<Site> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        contact_email: "office@red-carabao.test"
    })
    .await?;
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        extra_rates: vec![ExtraRate { name: "Child".into(), price_centavos: 200_000 }],
    })
    .await?;
    let trip = trip(&package, date(2027, 1, 11), 4).await?;
    let booking = create!(Booking::factory() {
        departure: &trip,
        reference: "ABCD2345",
        source: BookingSource::Website,
        rates: vec![
            Rate { name: None, price_centavos: 300_000 },
            Rate { name: Some("Child".into()), price_centavos: 200_000 },
        ],
        cancellation_fees: vec![
            FeeStep { days_before: 7, percent: 0 },
            FeeStep { days_before: 0, percent: 50 },
        ],
    })
    .await?;

    Ok(Site {
        maya: create!(Guest::factory().lead() {
            booking: &booking,
            first_name: "Maya",
            last_name: "Santos",
            email: "maya@example.com",
            contact_number: "+63 917 555 0101",
            address: "12 Mabini Street",
            price_centavos: 300_000,
        })
        .await?,
        child: create!(Guest::factory() {
            booking: &booking,
            first_name: "Bea",
            last_name: "Cruz",
            rate_name: "Child",
            price_centavos: 200_000,
        })
        .await?,
        manager: User::factory().create().await?,
        mail: mail::fake(),
        trip,
        package,
        booking,
    })
}

async fn trip(package: &TourPackage, day: Date, capacity: i32) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: package,
        departs_on: day,
        decision_on: day,
        min_pax: 1,
        capacity: capacity,
    })
    .await
}

impl Site {
    async fn confirm(&self) -> laravel::Result<()> {
        for guest in [&self.maya, &self.child] {
            let mut guest = guest.clone();
            update!(guest {
                confirmed_at: laravel::now(),
                held_until: None::<Timestamp>
            })
            .await?;
        }

        Ok(())
    }

    fn codes(&self) -> Vec<String> {
        self.mail
            .queued::<OneTimeCode>()
            .iter()
            .map(|mail| mail.mailable().code.clone())
            .collect()
    }

    /// The booking with every guest, as it is now.
    async fn now(&self) -> laravel::Result<Booking> {
        Booking::query()
            .with(Booking::guests)
            .filter(Booking::id.eq(self.booking.id))
            .first_or_fail()
            .await
    }

    /// Open the limited view.
    async fn find(&self, app: &Application) -> TestResponse {
        let found = find(app, "ABCD2345", "Santos").await;
        found.assert_redirect_to("/my-booking");

        found
    }

    /// Open everything, with the code from the email.
    async fn open(&self, app: &Application) -> TestResponse {
        let found = self.find(app).await;
        app.post("/my-booking/code")
            .with_cookies_from(&found)
            .await
            .assert_redirect_to("/my-booking");
        let opened = enter(app, &found, self.codes().last().unwrap()).await;
        opened.assert_redirect_to("/my-booking").assert_valid(&[]);

        opened
    }

    fn told_office(&self) -> Vec<String> {
        self.mail
            .queued::<StaffAlert>()
            .iter()
            .map(|mail| {
                let html = mail.html().unwrap();
                assert!(mail.has_to("office@red-carabao.test"));
                assert!(!html.contains("Maya") && !html.contains("Santos") && !html.contains("maya@"));

                mail.subject().to_owned()
            })
            .collect()
    }

    fn told_guest(&self) -> Vec<String> {
        self.mail
            .sent::<GuestMail>()
            .iter()
            .map(|mail| mail.subject().to_owned())
            .collect()
    }
}

async fn find(app: &Application, reference: &str, last_name: &str) -> TestResponse {
    app.post("/my-booking")
        .form([("reference", reference), ("last_name", last_name)])
        .await
}

async fn enter(app: &Application, session: &TestResponse, code: &str) -> TestResponse {
    app.put("/my-booking/code")
        .with_cookies_from(session)
        .form([("code", code)])
        .await
}

fn details(changes: Value) -> Value {
    let mut guest = json!({
        "first_name": "Maya",
        "last_name": "Santos",
        "birthday": "1990-05-04",
        "nationality": "PH",
        "address": "12 Mabini Street",
        "email": "maya@example.com",
        "contact_number": "+63 917 555 0101",
        "rate_name": null,
    });
    guest
        .as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());

    json!({ "guest": guest })
}

async fn last_entry() -> laravel::Result<AuditLog> {
    AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await
}

#[laravel::test]
async fn a_booking_opens_with_its_reference_and_a_last_name(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;

    app.get("/my-booking?reference=abcd2345")
        .await
        .assert_inertia()
        .component("public/FindBooking")
        .equals("reference", "ABCD2345");

    // Every failure looks the same, so nobody learns which references exist...
    let mut problems = Vec::new();

    for (reference, last_name) in [("ABCD2345", "Reyes"), ("ZZZZ9999", "Santos"), ("ABCD2345", "Maya")] {
        let refused = find(&app, reference, last_name).await;
        refused.assert_invalid(&["reference"]);
        app.get("/my-booking")
            .with_cookies_from(&refused)
            .await
            .assert_inertia()
            .component("public/FindBooking")
            .satisfies("errors.reference", |text: String| {
                problems.push(text);
                true
            });
    }

    assert!(problems.len() == 3 && problems.iter().all(|problem| *problem == problems[0]));

    // Any guest's name works, typed in any way...
    let found = find(&app, " abcd-2345 ", " CRUZ ").await;
    let page = app.get("/my-booking").with_cookies_from(&found).await;

    for secret in [
        "Maya",
        "Santos",
        "Bea",
        "Cruz",
        "maya@",
        "example.com",
        "Mabini",
        "555 0101",
    ] {
        page.assert_dont_see(secret);
    }

    page.assert_inertia()
        .component("public/MyBooking")
        .equals("is_verified", false)
        .equals("state", "held")
        .equals("trip.title", "Bohol Day Tour")
        .equals("details.guests.0.name", "M••• S•••")
        .equals("details.code_goes_to", "m•••@e•••")
        .has_count("details.guests", 2)
        .missing("details.total_centavos");

    // A link to another booking doesn't show this one...
    app.get("/my-booking?reference=ZZZZ9999")
        .with_cookies_from(&found)
        .await
        .assert_inertia()
        .component("public/FindBooking");

    let left = app.delete("/my-booking").with_cookies_from(&found).await;
    app.get("/my-booking")
        .with_cookies_from(&left)
        .await
        .assert_inertia()
        .component("public/FindBooking");
    assert!(site.codes().is_empty());

    Ok(())
}

#[laravel::test]
async fn nobody_can_guess_for_long(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let other = create!(Booking::factory() { departure: &site.trip, reference: "WXYZ6789" }).await?;
    create!(Guest::factory().lead() { booking: &other, last_name: "Lim" }).await?;

    for _ in 0..10 {
        find(&app, "ABCD2345", "Reyes").await.assert_invalid(&["reference"]);
    }

    // Even the right name has to wait now...
    find(&app, "ABCD2345", "Santos").await.assert_invalid(&["reference"]);
    app.travel(16.minutes());
    find(&app, "ABCD2345", "Santos").await.assert_valid(&[]);

    // One booking takes only so many guesses in an hour, however patient someone is...
    for _ in 0..3 {
        for _ in 0..10 {
            find(&app, "ABCD2345", "Reyes").await;
        }

        app.travel(15.minutes());
    }

    for _ in 0..6 {
        find(&app, "ABCD2345", "Reyes").await;
    }

    find(&app, "ABCD2345", "Santos").await.assert_invalid(&["reference"]);
    find(&app, "WXYZ6789", "Lim").await.assert_valid(&[]);
    app.travel(61.minutes());
    find(&app, "ABCD2345", "Santos").await.assert_valid(&[]);

    Ok(())
}

#[laravel::test]
async fn a_code_from_the_lead_guests_email_opens_everything(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let found = site.find(&app).await;
    app.post("/my-booking/code").with_cookies_from(&found).await;

    let sent = site.mail.queued::<OneTimeCode>();
    let code = sent[0].mailable().code.clone();
    assert!(sent.len() == 1 && sent[0].has_to("maya@example.com"));
    assert!(code.len() == 6 && sent[0].html().unwrap().contains(&code));

    let wrong = if code == "000000" { "111111" } else { "000000" };
    enter(&app, &found, wrong).await.assert_invalid(&["code"]);

    let opened = enter(&app, &found, &format!("{} {}", &code[..3], &code[3..])).await;
    opened.assert_valid(&[]);
    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("is_verified", true)
        .equals("details.guests.0.name", "Maya Santos")
        .equals("details.guests.0.email", "maya@example.com")
        .equals("details.total_centavos", 500_000)
        .equals("details.can_change", true);

    // The code opened one browser. It doesn't open the next one...
    let other = site.find(&app).await;
    enter(&app, &other, &code).await.assert_invalid(&["code"]);

    // An hour later it asks again...
    app.travel(61.minutes());
    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("is_verified", false);

    Ok(())
}

#[laravel::test]
async fn a_code_stops_working(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let found = site.find(&app).await;
    let send = async || app.post("/my-booking/code").with_cookies_from(&found).await;

    // After ten minutes...
    send().await;
    app.travel(11.minutes());
    enter(&app, &found, &site.codes()[0]).await.assert_invalid(&["code"]);

    // When a newer one is sent...
    send().await;
    send().await;
    let codes = site.codes();

    if codes[1] != codes[2] {
        enter(&app, &found, &codes[1]).await.assert_invalid(&["code"]);
    }

    // After five wrong tries...
    let wrong = if codes[2] == "000000" { "111111" } else { "000000" };

    for _ in 0..5 {
        enter(&app, &found, wrong).await.assert_invalid(&["code"]);
    }

    enter(&app, &found, &codes[2]).await.assert_invalid(&["code"]);

    // And when the booking's address is no longer the one that got it...
    send().await;
    let mut maya = site.maya.clone();
    update!(maya {
        email: "new@example.com"
    })
    .await?;
    enter(&app, &found, &site.codes()[3]).await.assert_invalid(&["code"]);

    // Nobody can fill someone's mailbox...
    send().await.assert_valid(&[]);
    send().await.assert_invalid(&["code"]);
    assert_eq!(site.codes().len(), 5);

    let mut maya = Guest::find_or_fail(maya.id).await?;
    update!(maya { email: None::<String> }).await?;
    app.travel(61.minutes());
    send().await.assert_invalid(&["code"]);
    assert_eq!(site.codes().len(), 5);

    Ok(())
}

#[laravel::test]
async fn everything_else_needs_a_code(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let found = site.find(&app).await;
    let guest = format!("/my-booking/guests/{}", site.maya.id);

    for session in [None, Some(&found)] {
        for (method, path) in [
            ("PUT", "/my-booking"),
            ("GET", "/my-booking/guests/create"),
            ("POST", "/my-booking/guests"),
            ("GET", &format!("{guest}/edit")),
            ("PUT", &guest),
            ("GET", "/my-booking/move/create"),
            ("POST", "/my-booking/move"),
            ("DELETE", "/my-booking/move"),
            ("GET", "/my-booking/cancellation/create"),
            ("POST", "/my-booking/cancellation"),
            ("DELETE", "/my-booking/cancellation"),
        ] {
            let request = match method {
                "GET" => app.get(path),
                "POST" => app.post(path),
                "PUT" => app.put(path),
                _ => app.delete(path),
            };
            let request = match session {
                Some(session) => request.with_cookies_from(session),
                None => request,
            };
            let response = request.await;
            response.assert_redirect_to("/my-booking").assert_dont_see("Maya");
        }
    }

    // A code can't be asked for or entered before a booking is found...
    app.post("/my-booking/code").await.assert_redirect_to("/my-booking");
    app.put("/my-booking/code")
        .form([("code", "123456")])
        .await
        .assert_redirect_to("/my-booking");
    assert!(site.codes().is_empty());

    Ok(())
}

#[laravel::test]
async fn another_companys_booking_is_never_found(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let other = isla_verde("isla@example.com").await?;
    let there = "http://isla-verde.tourkada.test";

    find(&app, &other.booking.reference, "Isla Verde Guest")
        .await
        .assert_invalid(&["reference"]);

    let opened = site.open(&app).await;
    app.get(format!("{there}/my-booking"))
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .component("public/FindBooking");

    for guest in [other.guest.id, create_other_guest(&site.trip).await?] {
        app.get(format!("/my-booking/guests/{guest}/edit"))
            .with_cookies_from(&opened)
            .await
            .assert_not_found();
        app.put(format!("/my-booking/guests/{guest}"))
            .with_cookies_from(&opened)
            .json(details(json!({})))
            .await
            .assert_not_found();
    }

    Ok(())
}

/// Someone on the same trip, with a booking of their own.
async fn create_other_guest(trip: &Departure) -> laravel::Result<u64> {
    let booking = create!(Booking::factory() { departure: trip }).await?;

    Ok(create!(Guest::factory().lead() { booking: &booking }).await?.id)
}

#[laravel::test]
async fn a_booking_just_made_online_opens_without_searching(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let mut company = app::models::Company::query().first_or_fail().await?;
    update!(company {
        takes_online_bookings: true
    })
    .await?;
    let mut offer = String::new();
    app.get(format!("/book/{}", site.trip.id))
        .await
        .assert_inertia()
        .satisfies("offer", |shown: String| {
            offer = shown;
            true
        });
    let booked = app
        .post(format!("/book/{}", site.trip.id))
        .json(json!({
            "guests": [details(json!({ "last_name": "Lim" }))["guest"]],
            "emergency_contact_name": "Rosa Santos",
            "emergency_contact_number": "+63 917 555 0144",
            "accepts_terms": true,
            "offer": offer,
            "total_centavos": 350_000,
        }))
        .await;
    booked.assert_redirect_to("/booked");

    app.get("/my-booking")
        .with_cookies_from(&booked)
        .await
        .assert_inertia()
        .component("public/MyBooking")
        .equals("is_verified", false)
        .equals("details.guests.0.name", "M••• L•••");

    Ok(())
}

#[laravel::test]
async fn guests_correct_their_details(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let opened = site.open(&app).await;
    let child = format!("/my-booking/guests/{}", site.child.id);

    app.put(&child)
        .with_cookies_from(&opened)
        .json(details(json!({
            "first_name": "Beatriz",
            "last_name": "Cruz",
            "birthday": "2018-05-04",
            "email": null,
            "contact_number": null,
            "address": null,
            // The price isn't theirs to choose...
            "rate_name": null,
        })))
        .await
        .assert_redirect_to("/my-booking")
        .assert_valid(&[]);
    let guest = Guest::find_or_fail(site.child.id).await?;
    assert_eq!(guest.first_name.as_deref(), Some("Beatriz"));
    assert_eq!(
        (guest.rate_name.as_deref(), guest.price_centavos),
        (Some("Child"), 200_000)
    );

    let entry = last_entry().await?;
    assert_eq!(entry.actor_name.as_deref(), Some("The customer"));
    assert!(!format!("{entry:?}").contains("2018-05-04"));

    // The lead guest has to stay reachable...
    let lead = format!("/my-booking/guests/{}", site.maya.id);
    app.put(&lead)
        .with_cookies_from(&opened)
        .json(details(json!({ "email": null })))
        .await
        .assert_invalid(&["guest.email"]);

    let changed = app
        .put(&lead)
        .with_cookies_from(&opened)
        .json(details(json!({ "email": "new@example.com" })))
        .await;
    changed.assert_redirect_to("/my-booking").assert_valid(&[]);
    let warned = site.mail.queued::<AddressChanged>();
    assert!(warned.len() == 1 && warned[0].has_to("maya@example.com"));
    app.get("/my-booking")
        .with_cookies_from(&changed)
        .await
        .assert_inertia()
        .equals("is_verified", true)
        .equals("details.guests.0.email", "new@example.com");

    let mut package = site.package.clone();
    update!(package {
        pickup_places: vec![PickupPlace {
            name: "Alona Beach".to_owned(),
            minutes_before: 45
        }]
    })
    .await?;
    app.put("/my-booking")
        .with_cookies_from(&changed)
        .form([
            ("emergency_contact_name", "Rosa Santos"),
            ("emergency_contact_number", "+63 917 555 0144"),
            ("guest_request", "We need a child seat"),
            ("pickup_place", "Alona Beach"),
        ])
        .await
        .assert_redirect_to("/my-booking");
    // The office hears of it, in an email without their words...
    let alert = &site.mail.queued::<StaffAlert>()[0];
    assert!(!alert.html().unwrap().contains("child seat"));
    let booking = site.now().await?;
    assert_eq!(
        booking.emergency_contact_name.as_deref().map(String::as_str),
        Some("Rosa Santos")
    );
    assert_eq!(
        booking.guest_request.as_deref().map(String::as_str),
        Some("We need a child seat")
    );
    assert_eq!(booking.pickup_place.as_deref(), Some("Alona Beach"));
    assert_eq!(booking.source, BookingSource::Website);

    // Nothing changes after the trip has left...
    let mut trip = site.trip.clone();
    update!(trip {
        departs_on: date(2026, 12, 31),
        decision_on: date(2026, 12, 30)
    })
    .await?;
    app.put(&child)
        .with_cookies_from(&changed)
        .json(details(json!({})))
        .await
        .assert_invalid(&["status"]);
    app.put("/my-booking")
        .with_cookies_from(&changed)
        .form([
            ("emergency_contact_name", "Someone Else"),
            ("emergency_contact_number", "+63 917 555 0199"),
        ])
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn an_added_guest_gets_a_held_seat_at_the_bookings_price(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    site.confirm().await?;
    let opened = site.open(&app).await;
    let add = async |changes: Value| {
        app.post("/my-booking/guests")
            .with_cookies_from(&opened)
            .json(details(changes))
            .await
    };
    app.get("/my-booking/guests/create")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .component("public/MyGuest")
        .equals("rates.0.price_centavos", 300_000);

    add(json!({ "first_name": "Leo", "email": null, "contact_number": null, "address": null }))
        .await
        .assert_redirect_to("/my-booking")
        .assert_valid(&[]);
    let booking = site.now().await?;
    let leo = booking
        .guests
        .iter()
        .find(|guest| guest.first_name.as_deref() == Some("Leo"))
        .unwrap();
    assert_eq!(leo.price_centavos, 300_000);
    assert_eq!(leo.state_at(laravel::now().timestamp()), SeatState::Held);
    assert!(leo.birthday.is_some());
    assert_eq!(site.told_office(), ["Booking ABCD2345 has another guest"]);

    // They can add what is for one guest, and the lead guest has the rest...
    let mut package = site.package.clone();
    update!(package {
        extras: vec![
            Extra {
                name: "Kayak".into(),
                price_centavos: 50_000,
                per: ExtraPer::Guest
            },
            Extra {
                name: "Boat".into(),
                price_centavos: 400_000,
                per: ExtraPer::Booking
            },
        ],
    })
    .await?;
    app.get("/my-booking/guests/create")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .has_count("extras", 1);
    add(json!({ "first_name": "Kai", "extras": ["Boat"] }))
        .await
        .assert_invalid(&["extras"]);
    add(json!({ "first_name": "Kai", "extras": ["Kayak"] }))
        .await
        .assert_valid(&[]);
    assert_eq!(site.now().await?.total(), 1_150_000);

    // Somebody else took the last seat...
    create_other_guest(&site.trip).await?;
    add(json!({ "first_name": "Ana" })).await.assert_invalid(&["seats"]);

    let mut trip = site.trip.clone();
    update!(trip { capacity: 40 }).await?;

    for _ in 0..6 {
        add(json!({ "first_name": "Ana" })).await.assert_valid(&[]);
    }

    add(json!({ "first_name": "Ana" })).await.assert_invalid(&["status"]);
    assert_eq!(site.now().await?.guests.len(), 10);

    // Booking for this trip has closed...
    let mut leo = leo.clone();
    update!(leo {
        cancelled_at: laravel::now(),
        cancellation_reason: "Sick",
        cancellation_fee_centavos: 0
    })
    .await?;
    app.travel_to("2027-01-11T00:00:00Z".parse::<Timestamp>()?);
    let opened = site.open(&app).await;
    app.post("/my-booking/guests")
        .with_cookies_from(&opened)
        .json(details(json!({})))
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_customer_moves_when_a_manager_agrees(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    site.confirm().await?;
    let later = trip(&site.package, date(2027, 2, 1), 2).await?;
    // None of these can take them: too full, too soon, another tour...
    trip(&site.package, date(2027, 1, 20), 1).await?;
    trip(&site.package, date(2027, 1, 7), 10).await?;
    let elsewhere = trip(
        &create!(TourPackage::factory().published() { title: "Coron" }).await?,
        date(2027, 2, 1),
        10,
    )
    .await?;
    app.travel_to("2027-01-06T01:00:00Z".parse::<Timestamp>()?);
    let opened = site.open(&app).await;
    let ask = async |id: u64| {
        app.post("/my-booking/move")
            .with_cookies_from(&opened)
            .json(json!({ "departure_id": id, "note": "My flight changed" }))
            .await
    };

    app.get("/my-booking/move/create")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .component("public/MyMove")
        .has_count("choices", 1)
        .equals("choices.0.id", later.id)
        .equals("choices.0.total_centavos", 550_000)
        .equals("fee_centavos", 250_000);
    ask(elsewhere.id).await.assert_invalid(&["departure_id"]);
    ask(site.trip.id).await.assert_invalid(&["departure_id"]);
    ask(later.id).await.assert_redirect_to("/my-booking").assert_valid(&[]);
    ask(later.id).await.assert_invalid(&["status"]);
    assert_eq!(site.told_office(), ["Booking ABCD2345 asks for another date"]);
    assert_eq!(site.now().await?.departure_id, site.trip.id);

    // The price they saw is the price they get, even when the office answers later...
    let mut package = site.package.clone();
    update!(package {
        extra_rates: Vec::<ExtraRate>::new(),
        base_price_centavos: 900_000
    })
    .await?;
    app.travel_to("2027-01-08T01:00:00Z".parse::<Timestamp>()?);
    let request = MoveRequest::query().first_or_fail().await?;
    app.get("/bookings?show=requests")
        .acting_as(&site.manager)
        .await
        .assert_see("ABCD2345");
    app.get(format!("/bookings/{}", site.booking.id))
        .acting_as(&site.manager)
        .await
        .assert_inertia()
        .equals("move_requests.0.total_centavos", 550_000)
        .equals("move_requests.0.note", "My flight changed")
        .equals("history.0.actor_name", "The customer");
    app.post(format!("/move-requests/{}/approval", request.id))
        .acting_as(&site.manager)
        .await
        .assert_valid(&[]);

    let booking = site.now().await?;
    assert_eq!(booking.departure_id, later.id);
    assert_eq!(booking.total(), 550_000);
    assert_eq!(booking.days_left_when_moved, Some(5));
    assert!(booking.guests.iter().all(|guest| guest.confirmed_at.is_some()));
    assert_eq!(site.told_guest(), ["Your trip is now on Monday, February 1, 2027"]);
    app.post(format!("/move-requests/{}/refusal", request.id))
        .acting_as(&site.manager)
        .form([("reason", "Too late")])
        .await
        .assert_invalid(&["status"]);

    // The new trip is 24 days away, but cancelling still costs what it did 5 days before the old one (BR-2f)...
    let opened = site.open(&app).await;
    app.get("/my-booking/cancellation/create")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("guests.0.fee_centavos", 175_000)
        .equals("days_left_when_moved", 5);

    Ok(())
}

#[laravel::test]
async fn a_move_waits_for_seats_and_an_answer(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let later = trip(&site.package, date(2027, 1, 25), 2).await?;
    let opened = site.open(&app).await;
    let ask = async || {
        app.post("/my-booking/move")
            .with_cookies_from(&opened)
            .json(json!({ "departure_id": later.id }))
            .await
            .assert_valid(&[]);
    };
    let take_back = async || app.delete("/my-booking/move").with_cookies_from(&opened).await;
    let latest = async || {
        MoveRequest::query()
            .order_by(MoveRequest::id.desc())
            .first_or_fail()
            .await
    };

    ask().await;
    take_back().await.assert_valid(&[]);
    take_back().await.assert_invalid(&["status"]);
    assert_eq!(latest().await?.status, MoveRequestStatus::Withdrawn);

    // Someone took a seat on the new date in the meantime...
    ask().await;
    create_other_guest(&later).await?;
    let request = latest().await?;
    app.post(format!("/move-requests/{}/approval", request.id))
        .acting_as(&site.manager)
        .await
        .assert_invalid(&["seats"]);
    assert_eq!(site.now().await?.departure_id, site.trip.id);
    app.post(format!("/move-requests/{}/refusal", request.id))
        .acting_as(&site.manager)
        .form([("reason", "That date is full now.")])
        .await
        .assert_valid(&[]);
    let request = latest().await?;
    assert_eq!(request.status, MoveRequestStatus::Refused);
    assert_eq!(request.decided_by, Some(site.manager.id));
    assert_eq!(site.told_guest(), ["Your trip stays on Monday, January 11, 2027"]);
    assert!(
        site.mail.sent::<GuestMail>()[0]
            .html()
            .unwrap()
            .contains("That date is full now.")
    );

    // Nor does a booking that the office cancels...
    let roomy = trip(&site.package, date(2027, 1, 26), 10).await?;
    app.post("/my-booking/move")
        .with_cookies_from(&opened)
        .json(json!({ "departure_id": roomy.id }))
        .await
        .assert_valid(&[]);
    app.post(format!("/bookings/{}/cancellation", site.booking.id))
        .acting_as(&site.manager)
        .form([("asked_on", "2027-01-01"), ("reason", "They called")])
        .await
        .assert_valid(&[]);
    assert_eq!(latest().await?.status, MoveRequestStatus::Withdrawn);

    Ok(())
}

#[laravel::test]
async fn a_held_booking_moves_with_new_deadlines_for_its_seats(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let later = trip(&site.package, date(2027, 2, 1), 4).await?;
    let opened = site.open(&app).await;
    app.post("/my-booking/move")
        .with_cookies_from(&opened)
        .json(json!({ "departure_id": later.id }))
        .await
        .assert_valid(&[]);
    let request = MoveRequest::query().first_or_fail().await?;
    app.travel(3.hours());
    app.post(format!("/move-requests/{}/approval", request.id))
        .acting_as(&site.manager)
        .await
        .assert_valid(&[]);

    let booking = site.now().await?;
    let until = laravel::now().timestamp() + 24.hours();
    assert_eq!(booking.departure_id, later.id);
    assert_eq!(booking.state(), SeatState::Held);
    assert!(booking.guests.iter().all(|guest| guest.held_until == Some(until)));

    // Their seats ran out before anyone answered, so nothing can move...
    let back = trip(&site.package, date(2027, 2, 2), 4).await?;
    app.post("/my-booking/move")
        .with_cookies_from(&site.open(&app).await)
        .json(json!({ "departure_id": back.id }))
        .await
        .assert_valid(&[]);
    app.travel(25.hours());
    let request = MoveRequest::query()
        .order_by(MoveRequest::id.desc())
        .first_or_fail()
        .await?;
    app.post(format!("/move-requests/{}/approval", request.id))
        .acting_as(&site.manager)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn an_unconfirmed_booking_is_cancelled_at_once(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    // Six days before, when a confirmed guest would owe half...
    app.travel_to("2027-01-05T01:00:00Z".parse::<Timestamp>()?);
    let opened = site.open(&app).await;
    app.post("/my-booking/cancellation")
        .with_cookies_from(&opened)
        .json(json!({ "guest_ids": [site.maya.id, site.child.id], "reason": "Sick" }))
        .await
        .assert_redirect_to("/my-booking")
        .assert_valid(&[]);

    let booking = site.now().await?;
    assert_eq!(booking.state(), SeatState::Cancelled);
    assert!(
        booking
            .guests
            .iter()
            .all(|guest| guest.cancellation_fee_centavos == Some(0))
    );
    assert_eq!(site.told_office(), ["Booking ABCD2345 is cancelled"]);
    assert_eq!(last_entry().await?.actor_name.as_deref(), Some("The customer"));

    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("state", "cancelled")
        .equals("details.can_change", false);
    app.post("/my-booking/cancellation")
        .with_cookies_from(&opened)
        .json(json!({ "guest_ids": [site.maya.id], "reason": "Again" }))
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_confirmed_booking_is_cancelled_after_the_office_reads_it(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    site.confirm().await?;
    let stranger = create_other_guest(&site.trip).await?;
    app.travel_to("2027-01-05T01:00:00Z".parse::<Timestamp>()?);
    let opened = site.open(&app).await;
    let ask = async |ids: &[u64]| {
        app.post("/my-booking/cancellation")
            .with_cookies_from(&opened)
            .json(json!({ "guest_ids": ids, "reason": "Sick" }))
            .await
    };
    let latest = async || {
        CancellationRequest::query()
            .order_by(CancellationRequest::id.desc())
            .first_or_fail()
            .await
    };

    ask(&[]).await.assert_invalid(&["guest_ids"]);
    ask(&[site.maya.id, stranger]).await.assert_invalid(&["guest_ids"]);

    // Even for everyone, a confirmed booking waits for the office...
    ask(&[site.maya.id, site.child.id]).await.assert_valid(&[]);
    assert_eq!(site.now().await?.state(), SeatState::Confirmed);
    let later = trip(&site.package, date(2027, 2, 1), 10).await?;
    let move_there = async || {
        app.post("/my-booking/move")
            .with_cookies_from(&opened)
            .json(json!({ "departure_id": later.id }))
            .await
    };
    move_there().await.assert_invalid(&["status"]);
    app.delete("/my-booking/cancellation").with_cookies_from(&opened).await;
    move_there().await.assert_valid(&[]);

    // Whoever cancels no longer waits for another date...
    ask(&[site.child.id])
        .await
        .assert_redirect_to("/my-booking")
        .assert_valid(&[]);
    assert_eq!(site.now().await?.state(), SeatState::Confirmed);
    assert_eq!(
        MoveRequest::query().first_or_fail().await?.status,
        MoveRequestStatus::Withdrawn
    );
    assert_eq!(site.told_office().last().unwrap(), "Booking ABCD2345 asks to cancel");
    app.get("/my-booking")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("details.cancelling.fee_centavos", 100_000)
        .equals("details.cancelling.guests.0", "Bea Cruz");

    app.delete("/my-booking/cancellation")
        .with_cookies_from(&opened)
        .await
        .assert_valid(&[]);
    assert_eq!(latest().await?.status, CancellationRequestStatus::Withdrawn);

    ask(&[site.child.id]).await.assert_valid(&[]);
    app.post(format!("/cancellation-requests/{}/dismissal", latest().await?.id))
        .acting_as(&site.manager)
        .form([("reason", "You wrote that it was a mistake.")])
        .await
        .assert_valid(&[]);
    assert_eq!(site.told_guest(), ["About your request to cancel"]);

    // The fee counts from the day they asked, not from the day of the answer...
    ask(&[site.child.id]).await.assert_valid(&[]);
    app.travel_to("2027-01-09T01:00:00Z".parse::<Timestamp>()?);
    app.post(format!("/cancellation-requests/{}/acceptance", latest().await?.id))
        .acting_as(&site.manager)
        .await
        .assert_valid(&[]);
    let child = Guest::find_or_fail(site.child.id).await?;
    assert_eq!(child.cancellation_fee_centavos, Some(100_000));
    assert_eq!(site.told_guest()[1], "Your booking ABCD2345 has fewer guests now");
    let told = &site.mail.sent::<GuestMail>()[1];
    assert!(told.has_to("maya@example.com") && told.html().unwrap().contains("₱1,000.00"));

    Ok(())
}

#[laravel::test]
async fn changes_and_requests_cannot_flood_an_inbox(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    site.confirm().await?;
    let later = trip(&site.package, date(2027, 2, 1), 10).await?;
    // The browser keeps the cookies of the latest answer, which know the new address...
    let mut browser = site.open(&app).await;
    let change = async |browser: &TestResponse, email: &str| {
        app.put(format!("/my-booking/guests/{}", site.maya.id))
            .with_cookies_from(browser)
            .json(details(json!({ "email": email })))
            .await
    };

    for number in 0..3 {
        browser = change(&browser, &format!("maya{number}@example.com")).await;
        browser.assert_valid(&[]);
    }

    assert_eq!(site.mail.queued::<AddressChanged>().len(), 3);
    change(&browser, "stranger@example.com")
        .await
        .assert_invalid(&["guest.email"]);
    // Other details can still change...
    change(&browser, "maya2@example.com").await.assert_valid(&[]);

    for number in 0..11 {
        let asked = app
            .post("/my-booking/move")
            .with_cookies_from(&browser)
            .json(json!({ "departure_id": later.id }))
            .await;

        if number < 10 {
            asked.assert_valid(&[]);
        } else {
            asked.assert_invalid(&["status"]);
        }

        app.delete("/my-booking/move").with_cookies_from(&browser).await;
    }

    app.post("/my-booking/cancellation")
        .with_cookies_from(&browser)
        .json(json!({ "guest_ids": [site.maya.id], "reason": "Sick" }))
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn only_confirmed_guests_see_the_group_chat(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let chat = "https://chat.whatsapp.test/bohol";
    // A page writes the slashes of an address in another way, so look for a part without them...
    let part = "chat.whatsapp.test";
    let path = format!("/departures/{}/group-chat", site.trip.id);

    for link in [
        "chat.whatsapp.test/bohol",
        "javascript:alert(1)",
        "http://chat.whatsapp.test",
    ] {
        app.put(path.clone())
            .acting_as(&site.manager)
            .json(json!({ "group_chat_url": link }))
            .await
            .assert_invalid(&["group_chat_url"]);
    }
    app.put(path.clone())
        .acting_as(&site.manager)
        .json(json!({ "group_chat_url": chat }))
        .await
        .assert_valid(&[]);

    let browser = site.open(&app).await;
    app.get("/my-booking")
        .with_cookies_from(&browser)
        .await
        .assert_dont_see(part);
    app.get(format!("/tours/{}", site.package.slug))
        .await
        .assert_dont_see(part);

    site.confirm().await?;
    app.get("/my-booking")
        .with_cookies_from(&browser)
        .await
        .assert_inertia()
        .equals("details.group_chat_url", chat);
    app.post(format!("/bookings/{}/confirmation-email", site.booking.id))
        .acting_as(&site.manager)
        .await
        .assert_valid(&[]);
    assert!(site.mail.sent::<GuestMail>()[0].html().unwrap().contains(chat));

    // Someone who is no longer coming is not invited...
    app.post(format!("/bookings/{}/cancellation", site.booking.id))
        .acting_as(&site.manager)
        .json(json!({ "asked_on": "2027-01-01", "reason": "Ill" }))
        .await
        .assert_valid(&[]);
    assert!(!site.mail.sent::<GuestMail>()[1].html().unwrap().contains(part));
    app.get("/my-booking")
        .with_cookies_from(&browser)
        .await
        .assert_dont_see(part);

    Ok(())
}
