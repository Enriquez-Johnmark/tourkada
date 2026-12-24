use app::models::{
    AuditAction, AuditLog, BirthDate, Booking, Departure, DepartureStatus, Guest, GuestEmail, Payment, PaymentWay,
    User, Vehicle, VehicleKind,
};
use app::testing::red_carabao;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};

struct Trip {
    manager: User,
    guide: User,
    departure: Departure,
    booking: Booking,
    guest: Guest,
}

/// A trip on 1 February 2027 at 8 in the morning. Each test starts at 7, when guests gather.
async fn trip(app: &Application) -> laravel::Result<Trip> {
    red_carabao().await?;
    app.travel_to("2027-01-31T23:00:00Z".parse::<Timestamp>()?);

    let guide = User::factory().field_staff().create().await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
    })
    .await?;
    departure.staff().attach(&guide).await?;
    let booking = create!(Booking::factory() {
        departure: &departure,
        emergency_contact_name: "Rosa",
        emergency_contact_number: "+63 917 555 0144",
        guest_request: "Allergic to shrimp",
        office_note: "Owes us from last year",
    })
    .await?;
    let guest = create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "Jose",
        last_name: "Santos",
        birthday: BirthDate(date(1984, 6, 12)),
        address: "12 Mabini Street",
        nationality: "PH",
        email: "jose@example.com",
        price_centavos: 876_543,
    })
    .await?;

    Ok(Trip {
        manager: User::factory().create().await?,
        guide,
        departure,
        booking,
        guest,
    })
}

async fn mark(app: &Application, user: &User, guest: &Guest, mark: Option<&str>) -> TestResponse {
    app.put(format!("/guests/{}/check-in", guest.id))
        .json(json!({ "mark": mark }))
        .acting_as(user)
        .await
}

async fn history(booking: &Booking) -> laravel::Result<Vec<AuditAction>> {
    Ok(AuditLog::query()
        .filter(AuditLog::subject_id.eq(booking.id))
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.action)
        .collect())
}

#[laravel::test]
async fn field_staff_see_only_the_trips_they_run(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let stranger = User::factory().field_staff().create().await?;
    let page = format!("/departures/{}/check-in", trip.departure.id);
    let home = async |user: &User| app.get("/portal").acting_as(user).await;

    home(&trip.guide)
        .await
        .assert_inertia()
        .has_count("departures", 1)
        .equals("departures.0.id", trip.departure.id);
    home(&stranger).await.assert_inertia().has_count("departures", 0);

    app.get(&page).acting_as(&trip.guide).await.assert_ok();
    app.get(&page).acting_as(&trip.manager).await.assert_ok();
    app.get(&page).acting_as(&stranger).await.assert_forbidden();
    mark(&app, &stranger, &trip.guest, Some("arrived"))
        .await
        .assert_forbidden();
    assert_eq!(Guest::find_or_fail(trip.guest.id).await?.mark(), None);

    // Once the trip is completed, its guests' numbers are no longer on the guide's phone...
    app.travel(2.hours());
    app.post(format!("/departures/{}/completion", trip.departure.id))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    home(&trip.guide).await.assert_inertia().has_count("departures", 0);
    app.get(&page).acting_as(&trip.guide).await.assert_forbidden();
    app.get(&page).acting_as(&trip.manager).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_guide_never_receives_details_that_stay_in_the_office(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let page = app
        .get(format!("/departures/{}/check-in", trip.departure.id))
        .acting_as(&trip.guide)
        .await;

    for needed in [
        "Jose Santos",
        "+63 917 555 0101",
        "Rosa",
        "+63 917 555 0144",
        "Allergic to shrimp",
    ] {
        assert!(page.text().contains(needed), "{needed} is missing");
    }

    for private in [
        "1984-06-12",
        "12 Mabini Street",
        "jose@example.com",
        "876543",
        "\"PH\"",
        "Owes us",
        "office_note",
    ] {
        assert!(!page.text().contains(private), "{private} was sent to the guide");
    }

    Ok(())
}

#[laravel::test]
async fn a_mark_can_be_undone_until_the_departure_is_completed(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let current = async || Guest::find_or_fail(trip.guest.id).await;

    mark(&app, &trip.guide, &trip.guest, Some("no_show"))
        .await
        .assert_redirect();
    assert!(current().await?.no_show_at.is_some());

    // They were only late...
    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_redirect();
    let guest = current().await?;
    assert!(guest.arrived_at.is_some() && guest.no_show_at.is_none());

    mark(&app, &trip.guide, &trip.guest, None).await.assert_redirect();
    assert_eq!(current().await?.mark(), None);
    assert_eq!(
        history(&trip.booking).await?,
        [
            AuditAction::GuestNoShow,
            AuditAction::GuestArrived,
            AuditAction::GuestMarkRemoved
        ]
    );

    app.travel(2.hours());
    app.post(format!("/departures/{}/completion", trip.departure.id))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    mark(&app, &trip.manager, &trip.guest, Some("arrived"))
        .await
        .assert_invalid(&["mark"]);
    assert_eq!(current().await?.mark(), None);

    Ok(())
}

#[laravel::test]
async fn marking_the_same_guest_from_two_phones_is_fine(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;

    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_redirect();
    let first = Guest::find_or_fail(trip.guest.id).await?.arrived_at;
    app.travel(1.minute());
    mark(&app, &trip.manager, &trip.guest, Some("arrived"))
        .await
        .assert_redirect();

    assert_eq!(Guest::find_or_fail(trip.guest.id).await?.arrived_at, first);
    assert_eq!(history(&trip.booking).await?, [AuditAction::GuestArrived]);

    Ok(())
}

#[laravel::test]
async fn a_mark_from_a_place_without_a_signal_keeps_its_time(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let gathered = laravel::now().timestamp();
    let send = async |mark: Option<&str>, minutes_ago: i64| {
        app.put(format!("/guests/{}/check-in", trip.guest.id))
            .json(json!({ "mark": mark, "ago": minutes_ago * 60_000 }))
            .acting_as(&trip.guide)
            .await
            .assert_redirect();

        Guest::find_or_fail(trip.guest.id).await
    };

    // The boat is back in the harbor three hours later, and the phone sends the morning in order...
    app.travel(3.hours());
    assert!(send(Some("no_show"), 180).await?.no_show_at.is_some());
    let guest = send(Some("arrived"), 170).await?;
    assert_eq!(guest.arrived_at, Some(gathered + 10.minutes()));
    assert_eq!(guest.no_show_at, None);

    // ...and once more, because it never heard back. Nothing older undoes what came later.
    send(Some("no_show"), 180).await?;
    let again = send(Some("arrived"), 170).await?;
    assert_eq!(again.arrived_at, guest.arrived_at);
    assert_eq!(
        history(&trip.booking).await?,
        [AuditAction::GuestNoShow, AuditAction::GuestArrived]
    );

    mark(&app, &trip.manager, &trip.guest, None).await.assert_redirect();
    assert_eq!(send(Some("arrived"), 5).await?.mark(), None, "a Manager decided since");

    Ok(())
}

#[laravel::test]
async fn a_phone_keeps_the_list_only_around_the_trip(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let path = format!("/departures/{}/check-in", trip.departure.id);
    let is_kept = async |time: &str| {
        app.travel_to(time.parse::<Timestamp>()?);
        let mut answers = Vec::new();

        for page in ["/portal", path.as_str()] {
            app.get(page).acting_as(&trip.guide).await.assert_inertia().satisfies(
                "kept_until",
                |until: Option<Timestamp>| {
                    answers.push(until);
                    true
                },
            );
        }

        assert_eq!(answers[0], answers[1]);

        Ok::<_, laravel::Error>(answers[0])
    };

    // Two days before, the day before, the day itself and the day after, in the Philippines...
    let until = Some("2027-02-01T16:00:00Z".parse::<Timestamp>()?);
    assert_eq!(is_kept("2027-01-30T15:59:00Z").await?, None);
    assert_eq!(is_kept("2027-01-30T16:00:00Z").await?, until);
    assert_eq!(is_kept("2027-02-01T15:59:00Z").await?, until);
    assert_eq!(is_kept("2027-02-01T16:00:00Z").await?, None);

    app.travel_to("2027-02-01T01:00:00Z".parse::<Timestamp>()?);
    app.post(format!("/departures/{}/completion", trip.departure.id))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    app.get(&path)
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .satisfies("kept_until", |until: Option<Timestamp>| until.is_none());

    Ok(())
}

#[laravel::test]
async fn only_confirmed_guests_are_marked_and_only_from_the_day_of_the_trip(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let held = Guest::factory().for_(Guest::booking, &trip.booking).create().await?;
    let cancelled = Guest::factory()
        .confirmed()
        .cancelled()
        .for_(Guest::booking, &trip.booking)
        .create()
        .await?;

    for guest in [&held, &cancelled] {
        mark(&app, &trip.guide, guest, Some("arrived"))
            .await
            .assert_invalid(&["mark"]);
    }

    app.get(format!("/departures/{}/check-in", trip.departure.id))
        .acting_as(&trip.guide)
        .await
        .assert_inertia()
        .has_count("bookings.0.guests", 1)
        .equals("is_open", true);

    // It is still 31 January in the Philippines...
    app.travel_to("2027-01-31T15:59:00Z".parse::<Timestamp>()?);
    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_invalid(&["mark"]);

    Ok(())
}

#[laravel::test]
async fn a_manager_overrides_a_no_show_with_a_reason(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let send = async |user: &User, reason: &str| {
        app.post(format!("/guests/{}/no-show-override", trip.guest.id))
            .json(json!({ "reason": reason }))
            .acting_as(user)
            .await
    };

    send(&trip.manager, "Hospital").await.assert_invalid(&["status"]);
    mark(&app, &trip.guide, &trip.guest, Some("no_show"))
        .await
        .assert_redirect();
    send(&trip.guide, "Hospital").await.assert_forbidden();
    send(&trip.manager, "").await.assert_invalid(&["reason"]);

    // The guest may explain only after the trip is over...
    app.travel(2.hours());
    app.post(format!("/departures/{}/completion", trip.departure.id))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    send(&trip.manager, "Hospital").await.assert_redirect();

    let guest = Guest::find_or_fail(trip.guest.id).await?;
    assert_eq!(guest.no_show_override_reason.as_deref(), Some("Hospital"));
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::NoShowOverridden))
        .first_or_fail()
        .await?;
    assert_eq!(
        entry.after,
        Some(json!({ "guest": "Jose Santos", "reason": "Hospital" }))
    );

    Ok(())
}

#[laravel::test]
async fn arriving_late_ends_an_override(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;

    mark(&app, &trip.guide, &trip.guest, Some("no_show"))
        .await
        .assert_redirect();
    app.post(format!("/guests/{}/no-show-override", trip.guest.id))
        .json(json!({ "reason": "Traffic" }))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_redirect();

    assert_eq!(Guest::find_or_fail(trip.guest.id).await?.no_show_override_reason, None);

    Ok(())
}

async fn hand_over(app: &Application, user: &User, booking: &Booking, amount_centavos: i64, key: &str) -> TestResponse {
    app.post(format!("/bookings/{}/cash", booking.id))
        .json(json!({ "amount_centavos": amount_centavos, "key": key }))
        .acting_as(user)
        .await
}

const FIRST: &str = "00112233445566778899aabbccddeeff";
const SECOND: &str = "ffeeddccbbaa99887766554433221100";

#[laravel::test]
async fn a_guest_joins_once_the_guide_has_the_money(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentWay::factory().create().await?;
    let path = format!("/departures/{}/check-in", trip.departure.id);

    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_invalid(&["mark"]);
    app.get(&path)
        .acting_as(&trip.guide)
        .await
        .assert_inertia()
        .equals("bookings.0.balance.left_centavos", 876_543)
        .equals("cash", json!([]));

    hand_over(&app, &trip.guide, &trip.booking, 876_544, FIRST)
        .await
        .assert_invalid(&["amount_centavos"]);
    hand_over(&app, &trip.guide, &trip.booking, 800_000, FIRST)
        .await
        .assert_redirect();
    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_invalid(&["mark"]);

    // A weak signal, so the phone sends the same money again...
    hand_over(&app, &trip.guide, &trip.booking, 800_000, FIRST)
        .await
        .assert_redirect();
    assert_eq!(Payment::query().count().await?, 1);
    hand_over(&app, &trip.manager, &trip.booking, 76_543, SECOND)
        .await
        .assert_redirect();
    hand_over(&app, &trip.guide, &trip.booking, 1, "0123456789abcdef0123")
        .await
        .assert_invalid(&["amount_centavos"]);

    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_redirect();
    app.get(&path)
        .acting_as(&trip.guide)
        .await
        .assert_inertia()
        .equals("bookings.0.balance", None::<i64>)
        .equals("bookings.0.guests.0.mark", "arrived")
        .has_count("cash", 2);
    assert_eq!(
        GuestEmail::query().count().await?,
        2,
        "the guest gets a receipt for each amount"
    );
    assert_eq!(
        history(&trip.booking).await?,
        [
            AuditAction::PaymentRecorded,
            AuditAction::GuestEmailed,
            AuditAction::PaymentRecorded,
            AuditAction::GuestEmailed,
            AuditAction::GuestArrived
        ]
    );

    Ok(())
}

#[laravel::test]
async fn cash_from_a_place_without_a_signal_keeps_its_day(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentWay::factory().create().await?;
    app.travel(26.hours());

    app.post(format!("/bookings/{}/cash", trip.booking.id))
        .json(json!({ "amount_centavos": 876_543, "key": FIRST, "ago": 25 * 3_600_000 }))
        .acting_as(&trip.guide)
        .await
        .assert_redirect();
    assert_eq!(Payment::query().first_or_fail().await?.paid_on, date(2027, 2, 1));

    Ok(())
}

#[laravel::test]
async fn only_those_who_run_the_trip_take_money_and_only_during_it(app: Application) -> laravel::Result<()> {
    let mut trip = trip(&app).await?;
    PaymentWay::factory().create().await?;
    let other = User::factory().field_staff().create().await?;

    hand_over(&app, &other, &trip.booking, 1_000, FIRST)
        .await
        .assert_forbidden();
    app.travel_to("2027-01-31T15:00:00Z".parse::<Timestamp>()?);
    hand_over(&app, &trip.guide, &trip.booking, 1_000, FIRST)
        .await
        .assert_invalid(&["amount_centavos"]);

    app.travel_to("2027-02-01T10:00:00Z".parse::<Timestamp>()?);
    laravel::model::update!(trip.departure {
        status: DepartureStatus::Completed
    })
    .await?;
    hand_over(&app, &trip.guide, &trip.booking, 1_000, FIRST)
        .await
        .assert_forbidden();
    hand_over(&app, &trip.manager, &trip.booking, 1_000, FIRST)
        .await
        .assert_invalid(&["amount_centavos"]);
    assert_eq!(Payment::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_manager_lets_a_guest_join_who_owes_money(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentWay::factory().create().await?;
    let path = format!("/bookings/{}/balance-exception", trip.booking.id);
    let form = json!({ "reason": "Their office pays on Friday" });

    app.post(&path)
        .json(form.clone())
        .acting_as(&trip.guide)
        .await
        .assert_forbidden();
    app.post(&path)
        .json(json!({ "reason": "" }))
        .acting_as(&trip.manager)
        .await
        .assert_invalid(&["reason"]);
    app.post(&path)
        .json(form)
        .acting_as(&trip.manager)
        .await
        .assert_redirect();

    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_redirect();
    app.get(format!("/departures/{}/check-in", trip.departure.id))
        .acting_as(&trip.guide)
        .await
        .assert_inertia()
        .equals("bookings.0.balance.left_centavos", 876_543)
        .equals("bookings.0.balance.exception_reason", "Their office pays on Friday");
    assert_eq!(
        history(&trip.booking).await?,
        [AuditAction::BalanceExcepted, AuditAction::GuestArrived]
    );

    Ok(())
}

#[laravel::test]
async fn a_seat_that_nobody_confirmed_keeps_no_one_from_the_trip(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentWay::factory().create().await?;
    let waiting = Guest::factory().for_(Guest::booking, &trip.booking).create().await?;

    hand_over(&app, &trip.guide, &trip.booking, 876_543, FIRST)
        .await
        .assert_redirect();
    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_redirect();
    assert_eq!(Guest::find_or_fail(waiting.id).await?.confirmed_at, None);

    Ok(())
}

#[laravel::test]
async fn a_late_guest_pays_the_whole_price_and_not_the_fee(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    PaymentWay::factory().create().await?;

    mark(&app, &trip.guide, &trip.guest, Some("no_show"))
        .await
        .assert_redirect();
    // Not coming costs nothing now, and coming still does...
    app.post(format!("/guests/{}/no-show-override", trip.guest.id))
        .json(json!({ "reason": "Hospital" }))
        .acting_as(&trip.manager)
        .await
        .assert_redirect();
    mark(&app, &trip.guide, &trip.guest, Some("arrived"))
        .await
        .assert_invalid(&["mark"]);

    Ok(())
}

#[laravel::test]
async fn the_port_gets_everyone_on_board_and_nothing_else(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let leaves = laravel::now().timestamp();
    let path = format!("/departures/{}/passengers", trip.departure.id);
    let boat = create!(Vehicle::factory() { name: "MB Amihan", kind: VehicleKind::Boat }).await?;
    trip.departure.vehicles().attach(&boat).await?;
    // Turns 9 the day after the trip, then a baby and someone who never came...
    for (name, birthday) in [
        ("Mia", date(2018, 2, 2)),
        ("Ben", date(2026, 3, 1)),
        ("Late", date(1990, 1, 1)),
    ] {
        create!(Guest::factory().confirmed() {
            booking: &trip.booking,
            first_name: name,
            last_name: "Santos",
            birthday: BirthDate(birthday),
        })
        .await?;
    }
    let late = Guest::query().filter(Guest::first_name.eq("Late")).sole().await?;
    mark(&app, &trip.guide, &late, Some("no_show")).await.assert_redirect();

    let page = app.get(&path).acting_as(&trip.guide).await;
    page.assert_inertia()
        .has_count("passengers", 3)
        .equals("passengers.0.name", "Jose Santos")
        .equals("passengers.0.age", 42)
        .equals("passengers.0.address", "12 Mabini Street")
        .equals("passengers.0.companion", serde_json::Value::Null)
        .equals("passengers.1.age", 8)
        .equals("passengers.1.companion", "Jose Santos")
        .equals("passengers.2.age", 0)
        .equals("trip.boats.0", "MB Amihan");

    for private in ["1984", "+63 917", "jose@example.com", "shrimp", "last year", "8765"] {
        assert!(!page.text().contains(private), "{private} is on the list");
    }

    // Only for those who run it, and not long before...
    let stranger = User::factory().field_staff().create().await?;
    app.get(&path).acting_as(&stranger).await.assert_forbidden();
    app.get(format!("/departures/{}/check-in", trip.departure.id))
        .acting_as(&trip.guide)
        .await
        .assert_inertia()
        .equals("needs_passenger_list", true);
    app.travel_to(leaves - 48.hours());
    app.get(&path).acting_as(&trip.guide).await.assert_forbidden();
    app.get(&path).acting_as(&trip.manager).await.assert_ok();

    Ok(())
}
