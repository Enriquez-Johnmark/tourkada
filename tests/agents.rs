use app::mail::StaffAlert;
use app::models::{
    AuditAction, AuditLog, Booking, BookingSource, Departure, DepartureStatus, Guest, SeatState, TourPackage, User,
};
use app::testing::{red_carabao, sign_in};
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines, a month before a trip with 4 seats.
struct Office {
    manager: User,
    pilar: User,
    trip: Departure,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "office@red-carabao.test"
    })
    .await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
        base_price_centavos: 250_000,
        booking_cutoff_hours: 24,
    })
    .await?;

    Ok(Office {
        manager: User::factory().create().await?,
        pilar: create!(User::factory().agent() { name: "Pilar" }).await?,
        trip: create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &package,
            departs_on: date(2027, 2, 1),
            decision_on: date(2027, 1, 25),
            capacity: 4,
            min_pax: 1,
        })
        .await?,
    })
}

impl Office {
    async fn book(&self, app: &Application, agent: &User, guests: usize) -> TestResponse {
        app.post(format!("/agent/departures/{}/bookings", self.trip.id))
            .json(json!({
                "seats": [{ "rate_name": null, "count": guests }],
                "last_name": "Reyes",
                "contact_number": "+63 917 555 0101",
                // What only a Manager may choose, so all of this is ignored...
                "status": "confirmed",
                "hold_until": "2027-01-20T09:00",
                "over_capacity_reason": "Because I say so",
                "agent_id": self.manager.id,
                "source": "phone",
            }))
            .acting_as(agent)
            .await
    }

    async fn booking(&self, app: &Application, agent: &User, guests: usize) -> laravel::Result<Booking> {
        self.book(app, agent, guests)
            .await
            .assert_redirect_contains("/agent/bookings/");

        latest_booking().await
    }
}

async fn latest_booking() -> laravel::Result<Booking> {
    Booking::query()
        .with(Booking::guests)
        .order_by(Booking::id.desc())
        .first_or_fail()
        .await
}

async fn lead(booking: &Booking) -> laravel::Result<Guest> {
    Guest::query()
        .filter(Guest::booking_id.eq(booking.id) & Guest::is_lead.eq(true))
        .first_or_fail()
        .await
}

async fn send(app: &Application, user: &User, method: &str, path: &str, form: Value) -> TestResponse {
    match method {
        "GET" => app.get(path),
        "PUT" => app.put(path).json(form),
        _ => app.post(path).json(form),
    }
    .acting_as(user)
    .await
}

#[laravel::test]
async fn an_agent_holds_seats_and_only_a_manager_confirms_them(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    app.get("/portal")
        .acting_as(&office.pilar)
        .await
        .assert_redirect_to("/agent/bookings");

    let booking = office.booking(&app, &office.pilar, 3).await?;
    assert_eq!(booking.state(), SeatState::Held);
    assert_eq!(
        (
            booking.source,
            booking.agent_id,
            booking.over_capacity_reason.as_deref()
        ),
        (BookingSource::Agent, Some(office.pilar.id), None)
    );
    let deadline: Timestamp = "2027-01-02T01:00:00Z".parse()?;
    assert!(booking.guests.iter().all(|guest| guest.held_until == Some(deadline)));

    let confirm = format!("/bookings/{}/confirmation", booking.id);
    send(&app, &office.pilar, "POST", &confirm, json!({}))
        .await
        .assert_forbidden();
    send(&app, &office.manager, "POST", &confirm, json!({}))
        .await
        .assert_redirect();
    assert_eq!(latest_booking().await?.state(), SeatState::Confirmed);

    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("agent", "Pilar");
    app.get("/bookings")
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("bookings.data.0.agent", "Pilar");

    Ok(())
}

#[laravel::test]
async fn agents_get_the_same_seat_rules_as_everyone(app: Application) -> laravel::Result<()> {
    let mut office = office(&app).await?;
    office.book(&app, &office.pilar, 5).await.assert_invalid(&["seats"]);
    office.book(&app, &office.pilar, 0).await.assert_invalid(&["seats"]);

    let booking = office.booking(&app, &office.pilar, 3).await?;
    office.book(&app, &office.pilar, 2).await.assert_invalid(&["seats"]);
    let guests = format!("/agent/bookings/{}/guests", booking.id);
    send(&app, &office.pilar, "POST", &guests, json!({}))
        .await
        .assert_redirect();
    send(&app, &office.pilar, "POST", &guests, json!({}))
        .await
        .assert_invalid(&["seats"]);
    let booking = latest_booking().await?;
    assert_eq!(booking.guests.len(), 4);
    assert!(booking.guests.iter().all(|guest| guest.confirmed_at.is_none()));

    // A hold that ran out frees the seats, but never past the booking cutoff...
    app.travel(25.hours());
    office.booking(&app, &office.pilar, 4).await?;
    app.travel_to("2027-01-31T01:00:00Z".parse::<Timestamp>()?);
    office
        .book(&app, &office.pilar, 1)
        .await
        .assert_invalid(&["hold_until"]);

    // A draft is the company's own business...
    update!(office.trip {
        status: DepartureStatus::Draft
    })
    .await?;
    let path = format!("/agent/departures/{}/bookings/create", office.trip.id);
    app.get(&path).acting_as(&office.pilar).await.assert_not_found();
    office.book(&app, &office.pilar, 1).await.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_trip_that_left_this_morning_is_no_longer_offered(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;

    for (now, offered) in [("2027-01-31T23:59:00Z", 1), ("2027-02-01T00:00:00Z", 0)] {
        app.travel_to(now.parse::<Timestamp>()?);

        for (user, page) in [
            (&office.pilar, "/agent/bookings/create"),
            (&office.manager, "/bookings/create"),
        ] {
            app.get(page)
                .acting_as(user)
                .await
                .assert_inertia()
                .has_count("departures.data", offered);
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_agent_reaches_only_their_own_bookings(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let ramon = User::factory().agent().create().await?;
    let booking = office.booking(&app, &office.pilar, 1).await?;
    let guest = lead(&booking).await?;
    let by_staff = create!(Booking::factory() { departure: &office.trip }).await?;
    let staff_guest = Guest::factory().lead().for_(Guest::booking, &by_staff).create().await?;

    for (booking, guest, agent) in [
        (&booking, &guest, &ramon),
        (&by_staff, &staff_guest, &ramon),
        (&by_staff, &staff_guest, &office.pilar),
    ] {
        let path = format!("/agent/bookings/{}", booking.id);
        let requests = [
            ("GET", path.clone()),
            ("PUT", path.clone()),
            ("POST", format!("{path}/cancellation")),
            ("GET", format!("{path}/guests/create")),
            ("POST", format!("{path}/guests")),
            ("GET", format!("{path}/guests/{}/edit", guest.id)),
            ("PUT", format!("{path}/guests/{}", guest.id)),
        ];

        for (method, path) in requests {
            let form = json!({ "reason": "Mine now", "last_name": "Cruz", "email": "cruz@example.com" });
            send(&app, agent, method, &path, form).await.assert_not_found();
        }
    }

    // Someone else's guest doesn't open through a booking of their own...
    let mixed = format!("/agent/bookings/{}/guests/{}/edit", booking.id, staff_guest.id);
    app.get(&mixed).acting_as(&office.pilar).await.assert_not_found();

    let list = async |agent: &User, search: &str| {
        app.get(format!("/agent/bookings?search={search}"))
            .acting_as(agent)
            .await
            .assert_inertia()
            .has_count("bookings.data", usize::from(agent.id == office.pilar.id));
    };
    for search in ["", "Reyes", &booking.reference] {
        list(&office.pilar, search).await;
        list(&ramon, search).await;
    }

    Ok(())
}

#[laravel::test]
async fn an_agent_keeps_details_up_to_date_but_not_prices(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut booking = office.booking(&app, &office.pilar, 1).await?;
    let guest = lead(&booking).await?;
    let path = format!("/agent/bookings/{}", booking.id);
    let rates = json!([
        { "name": null, "price_centavos": 250_000 },
        { "name": "Child", "price_centavos": 100 },
    ]);
    update!(booking {
        rates: serde_json::from_value::<Vec<app::models::Rate>>(rates)?
    })
    .await?;

    let form = json!({ "last_name": "Cruz", "email": "cruz@example.com", "rate_name": "Child" });
    let edit = format!("{path}/guests/{}", guest.id);
    send(&app, &office.pilar, "PUT", &edit, form.clone())
        .await
        .assert_redirect();
    let guest = lead(&booking).await?;
    assert_eq!(
        (
            guest.last_name.as_deref(),
            guest.rate_name.as_deref(),
            guest.price_centavos
        ),
        (Some("Cruz"), None, 250_000)
    );

    update!(booking {
        office_note: "Owes us from last year"
    })
    .await?;
    let mail = mail::fake();
    let contact = json!({
        "emergency_contact_name": "Lola",
        "emergency_contact_number": "+63 917 555 0199",
        "guest_request": "Allergic to shrimp",
        "source": "phone",
        "office_note": "Nothing to see",
    });
    send(&app, &office.pilar, "PUT", &path, contact).await.assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(
        booking.emergency_contact_name.as_deref().map(String::as_str),
        Some("Lola")
    );
    assert_eq!(booking.source, BookingSource::Agent);
    // What the office keeps to itself never reaches an agent, who can't change it either...
    assert_eq!(
        booking.office_note.as_deref().map(String::as_str),
        Some("Owes us from last year")
    );
    send(&app, &office.pilar, "GET", &path, json!({}))
        .await
        .assert_ok()
        .assert_see("Allergic to shrimp")
        .assert_dont_see("Owes us");
    assert_eq!(mail.queued::<StaffAlert>().len(), 1);

    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::GuestUpdated))
        .first_or_fail()
        .await?;
    assert_eq!(entry.actor_id, Some(office.pilar.id));

    // Once the trip has left, its guests are the company's business...
    app.travel_to("2027-02-02T01:00:00Z".parse::<Timestamp>()?);
    send(&app, &office.pilar, "PUT", &edit, form)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn an_agent_cancels_a_booking_until_the_company_confirms_it(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let reason = json!({ "reason": "They changed their mind" });

    let held = office.booking(&app, &office.pilar, 2).await?;
    let path = format!("/agent/bookings/{}/cancellation", held.id);
    send(&app, &office.pilar, "POST", &path, json!({}))
        .await
        .assert_invalid(&["reason"]);
    send(&app, &office.pilar, "POST", &path, reason.clone())
        .await
        .assert_redirect();
    assert_eq!(latest_booking().await?.state(), SeatState::Cancelled);

    let confirmed = office.booking(&app, &office.pilar, 2).await?;
    let mut guest = lead(&confirmed).await?;
    update!(guest {
        confirmed_at: laravel::now()
    })
    .await?;
    let path = format!("/agent/bookings/{}/cancellation", confirmed.id);
    send(&app, &office.pilar, "POST", &path, reason)
        .await
        .assert_invalid(&["status"]);
    assert_eq!(latest_booking().await?.state(), SeatState::Confirmed);

    Ok(())
}

#[laravel::test]
async fn the_agents_page_leaves_out_what_the_office_keeps_to_itself(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut booking = office.booking(&app, &office.pilar, 1).await?;
    update!(booking {
        over_capacity_reason: "Boss's cousin"
    })
    .await?;
    let mut guest = lead(&booking).await?;
    let now = laravel::now().timestamp();
    update!(guest {
        confirmed_at: now,
        no_show_at: now,
        no_show_override_reason: "Traffic, says the guide",
    })
    .await?;

    let page = app
        .get(format!("/agent/bookings/{}", booking.id))
        .acting_as(&office.pilar)
        .await;
    page.assert_ok().assert_see("Reyes");
    assert!(!page.text().contains("cousin"));
    assert!(!page.text().contains("Traffic"));

    Ok(())
}

#[laravel::test]
async fn suspending_an_agent_signs_them_out_and_keeps_their_bookings(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let ana = User::factory().admin().create().await?;
    let booking = office.booking(&app, &office.pilar, 2).await?;
    let session = sign_in(&app, &office.pilar).await?;
    app.get("/agent/bookings").with_cookies_from(&session).await.assert_ok();

    let staff = format!("/staff/{}", office.pilar.id);
    app.delete(&staff).acting_as(&ana).await.assert_invalid(&["staff"]);
    app.post(format!("{staff}/suspension"))
        .acting_as(&ana)
        .await
        .assert_redirect();

    app.get("/agent/bookings")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    let kept = latest_booking().await?;
    assert_eq!((kept.id, kept.agent_id), (booking.id, Some(office.pilar.id)));
    assert_eq!(kept.state(), SeatState::Held);

    // One who brought nothing can be deleted...
    let ramon = User::factory().agent().create().await?;
    app.delete(format!("/staff/{}", ramon.id))
        .acting_as(&ana)
        .await
        .assert_redirect_to("/staff");

    Ok(())
}

#[laravel::test]
async fn an_agent_never_runs_a_trip(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let path = format!("/departures/{}", office.trip.id);
    app.put(format!("{path}/staff"))
        .json(json!({ "user_ids": [office.pilar.id] }))
        .acting_as(&office.manager)
        .await
        .assert_invalid(&["user_ids"]);
    app.get(format!("{path}/edit"))
        .acting_as(&office.manager)
        .await
        .assert_dont_see("Pilar");

    // Not even one who was field staff before...
    office.trip.staff().attach(&office.pilar).await?;
    app.get(format!("{path}/check-in"))
        .acting_as(&office.pilar)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_agent_waits_until_booking_opens_like_everyone(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut package = TourPackage::query().first_or_fail().await?;
    update!(package { booking_opens_days: 30 }).await?;

    app.get(format!("/agent/departures/{}/bookings/create", office.trip.id))
        .acting_as(&office.pilar)
        .await
        .assert_inertia()
        .equals("opens_on", "2027-01-02");
    office.book(&app, &office.pilar, 1).await.assert_invalid(&["status"]);

    app.travel_to("2027-01-01T16:00:00Z".parse::<Timestamp>()?);
    office
        .book(&app, &office.pilar, 1)
        .await
        .assert_redirect_contains("/agent/bookings/");

    Ok(())
}
