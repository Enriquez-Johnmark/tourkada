use app::actions::seats::{self, Taken};
use app::jobs::CheckDepartures;
use app::mail::{GuestMail, StaffAlert};
use app::models::{
    Answer, AuditAction, AuditLog, Booking, DateChange, DateChangeAnswer, DateChangeStatus, Departure,
    DepartureSchedule, DepartureStatus, Guest, GuestEmail, GuestEmailKind, MoveRequest, MoveRequestStatus, SeatState,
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

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines. The trip is on 11 January.
struct Office {
    manager: User,
    package: TourPackage,
    trip: Departure,
    mail: MailFake,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let package = create!(TourPackage::factory().published() { title: "Bohol Day Tour" }).await?;

    Ok(Office {
        manager: create!(User::factory() { name: "Marco" }).await?,
        trip: trip(&package, date(2027, 1, 11), 12).await?,
        package,
        mail: mail::fake(),
    })
}

async fn trip(package: &TourPackage, day: Date, capacity: i32) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Confirmed) {
        tour_package: package,
        departs_on: day,
        decision_on: day,
        min_pax: 1,
        capacity: capacity,
    })
    .await
}

impl Office {
    async fn ask(&self, app: &Application, to: &Departure, changes: Value) -> TestResponse {
        let mut form = json!({ "new_departure_id": to.id, "reason": "Rough seas" });
        form.as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());

        app.post(format!("/departures/{}/date-change", self.trip.id))
            .json(form)
            .acting_as(&self.manager)
            .await
    }

    /// The Manager writes down what a guest said by phone.
    async fn record(&self, app: &Application, booking: &Booking, form: Value) -> laravel::Result<TestResponse> {
        let answer = answer_of(booking).await?;

        Ok(app
            .put(format!("/date-change-answers/{}", answer.id))
            .json(form)
            .acting_as(&self.manager)
            .await)
    }

    async fn cancel_trip(&self, app: &Application, trip: &Departure) -> TestResponse {
        app.post(format!("/departures/{}/cancellation", trip.id))
            .json(json!({ "reason": "Typhoon" }))
            .acting_as(&self.manager)
            .await
    }

    /// The link in the latest email to this address.
    fn link(&self, address: &str) -> String {
        self.mail
            .sent::<GuestMail>()
            .iter()
            .rev()
            .filter(|sent| sent.to().iter().any(|to| to.email() == address))
            .find_map(|sent| sent.mailable().answer_url.clone())
            .expect("an email with a link")
    }

    fn subjects(&self, address: &str) -> Vec<String> {
        self.mail
            .sent::<GuestMail>()
            .iter()
            .filter(|sent| sent.to().iter().any(|to| to.email() == address))
            .map(|sent| sent.subject().to_owned())
            .collect()
    }
}

async fn confirmed(trip: &Departure, email: Option<&str>, guests: usize) -> laravel::Result<Booking> {
    let booking = create!(Booking::factory() { departure: trip }).await?;
    create!(Guest::factory().lead().confirmed() { booking: &booking, last_name: "Reyes", email: email }).await?;

    for _ in 1..guests {
        create!(Guest::factory().confirmed() { booking: &booking }).await?;
    }

    Ok(booking)
}

async fn answer_of(booking: &Booking) -> laravel::Result<DateChangeAnswer> {
    DateChangeAnswer::query()
        .filter(DateChangeAnswer::booking_id.eq(booking.id))
        .order_by(DateChangeAnswer::id.desc())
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

async fn status_of(trip: &Departure) -> laravel::Result<DepartureStatus> {
    Ok(Departure::find_or_fail(trip.id).await?.status)
}

/// What everyone on a booking owes for cancelling.
fn fees(booking: &Booking) -> Vec<Option<i64>> {
    booking
        .guests
        .iter()
        .map(|guest| guest.cancellation_fee_centavos)
        .collect()
}

#[laravel::test]
async fn guests_move_only_after_they_accept(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 3).await?;
    let ana = confirmed(&office.trip, Some("ana@example.com"), 2).await?;
    let ben = confirmed(&office.trip, None, 1).await?;
    let own_request = create!(MoveRequest::factory() { booking: &ana, departure: &later }).await?;

    office.ask(&app, &later, json!({})).await.assert_redirect();

    // Nobody has moved, but the seats are held on both dates and nobody new can book the old one...
    assert_eq!(reload(&ana).await?.departure_id, office.trip.id);
    assert_eq!(seats::taken_on(&later).await?, Taken { confirmed: 0, held: 3 });
    assert_eq!(seats::taken_on(&office.trip).await?, Taken { confirmed: 3, held: 0 });
    for (closed, why) in [(&office.trip, "status"), (&later, "seats")] {
        app.post(format!("/departures/{}/bookings", closed.id))
            .json(json!({
                "source": "phone",
                "seats": [{ "rate_name": null, "count": 1 }],
                "last_name": "Cruz",
                "contact_number": "+63 917 555 0101",
                "status": "confirmed",
            }))
            .acting_as(&office.manager)
            .await
            .assert_invalid(&[why]);
    }

    app.get(format!("/departures/{}/date-change", office.trip.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .component("departures/DateChange")
        .equals("unreachable", 1)
        .has_count("change.answers", 2)
        .equals("change.answers.1.email", Value::Null);

    // The link needs no sign-in, and shows nothing about who booked...
    let link = office.link("ana@example.com");
    let page = app.get(&link).await;
    page.assert_ok()
        .assert_dont_see("Reyes")
        .assert_dont_see("ana@example.com");
    page.assert_inertia()
        .component("public/DateChange")
        .equals("answer", "waiting")
        .equals("offer.departs_on", "2027-01-20");
    app.post(&link)
        .json(json!({ "choice": "accept" }))
        .await
        .assert_redirect();

    let ana = reload(&ana).await?;
    assert_eq!((ana.departure_id, ana.state()), (later.id, SeatState::Confirmed));
    assert_eq!(ana.total(), 500_000, "at no extra cost");
    assert_eq!(
        MoveRequest::find_or_fail(own_request.id).await?.status,
        MoveRequestStatus::Withdrawn,
        "nobody has to answer what she asked for herself"
    );
    let moved = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::BookingMoved))
        .first_or_fail()
        .await?;
    assert_eq!(moved.actor_name.as_deref(), Some("The customer"));
    assert_eq!(seats::taken_on(&later).await?, Taken { confirmed: 2, held: 1 });
    assert_eq!(
        status_of(&office.trip).await?,
        DepartureStatus::Confirmed,
        "Ben still waits"
    );
    assert_eq!(
        office.subjects("ana@example.com"),
        [
            "Can your trip move to Wednesday, January 20, 2027?",
            "Your trip is now on Wednesday, January 20, 2027"
        ]
    );

    // The link works once...
    app.post(&link)
        .json(json!({ "choice": "refund" }))
        .await
        .assert_invalid(&["choice"]);
    app.get(&link).await.assert_inertia().equals("answer", "accepted");
    assert_eq!(reload(&ana).await?.state(), SeatState::Confirmed);

    // Ben has no email, so he says no by phone, and then the old departure is over...
    office
        .record(&app, &ben, json!({ "choice": "refund" }))
        .await?
        .assert_redirect();
    let ben = reload(&ben).await?;
    assert_eq!((ben.state(), fees(&ben)), (SeatState::Cancelled, vec![Some(0)]));
    assert_eq!(answer_of(&ben).await?.answered_by, Some(office.manager.id));
    assert_eq!(seats::taken_on(&later).await?, Taken { confirmed: 2, held: 0 });
    assert_eq!(status_of(&office.trip).await?, DepartureStatus::Moved);

    Ok(())
}

#[laravel::test]
async fn guests_are_asked_only_about_a_date_that_can_take_them(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let ok = trip(&office.package, date(2027, 1, 20), 12).await?;
    office.ask(&app, &ok, json!({})).await.assert_invalid(&["status"]);

    confirmed(&office.trip, Some("ana@example.com"), 3).await?;
    let small = trip(&office.package, date(2027, 1, 20), 2).await?;
    office.ask(&app, &small, json!({})).await.assert_invalid(&["seats"]);

    let other_package = create!(TourPackage::factory().published() { title: "Cebu Day Tour" }).await?;
    let elsewhere = trip(&other_package, date(2027, 1, 20), 12).await?;
    let past = trip(&office.package, date(2026, 12, 20), 12).await?;
    for wrong in [&elsewhere, &past, &office.trip] {
        office
            .ask(&app, wrong, json!({}))
            .await
            .assert_invalid(&["new_departure_id"]);
    }

    for deadline in ["2027-01-01T08:00", "2027-01-11T08:01"] {
        office
            .ask(&app, &ok, json!({ "answer_by": deadline }))
            .await
            .assert_invalid(&["answer_by"]);
    }

    office.mail.assert_nothing_sent();
    office
        .ask(&app, &ok, json!({ "answer_by": "2027-01-11T08:00" }))
        .await
        .assert_redirect();
    office.ask(&app, &ok, json!({})).await.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn guests_have_three_days_or_until_the_trip_leaves(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    office.ask(&app, &later, json!({})).await.assert_redirect();
    let change = DateChange::query().first_or_fail().await?;
    assert_eq!(change.answer_by, "2027-01-04T01:00:00Z".parse()?);

    let near = trip(&office.package, date(2027, 1, 2), 12).await?;
    confirmed(&near, Some("ben@example.com"), 1).await?;
    app.post(format!("/departures/{}/date-change", near.id))
        .json(json!({ "new_departure_id": later.id, "reason": "Rough seas" }))
        .acting_as(&office.manager)
        .await
        .assert_redirect();
    let change = DateChange::query()
        .filter(DateChange::departure_id.eq(near.id))
        .first_or_fail()
        .await?;
    assert_eq!(change.answer_by, "2027-01-02T00:00:00Z".parse()?);

    Ok(())
}

#[laravel::test]
async fn a_date_change_can_be_withdrawn_until_someone_moves(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    let ana = confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    confirmed(&office.trip, Some("ben@example.com"), 1).await?;
    let path = format!("/departures/{}/date-change", office.trip.id);

    office.ask(&app, &later, json!({})).await.assert_redirect();
    let link = office.link("ana@example.com");
    app.delete(&path).acting_as(&office.manager).await.assert_redirect();

    assert!(Departure::find_or_fail(office.trip.id).await?.takes_bookings()?);
    assert_eq!(seats::taken_on(&later).await?, Taken::default());
    assert_eq!(
        office.subjects("ben@example.com").last().unwrap(),
        "Your trip stays on Monday, January 11, 2027"
    );
    app.post(&link)
        .json(json!({ "choice": "accept" }))
        .await
        .assert_invalid(&["choice"]);

    // Asked again, and this time Ana moves...
    office.ask(&app, &later, json!({})).await.assert_redirect();
    office
        .record(&app, &ana, json!({ "choice": "accept" }))
        .await?
        .assert_redirect();
    app.delete(&path)
        .json(json!({}))
        .acting_as(&office.manager)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_guest_who_says_no_chooses_another_date_or_a_full_refund(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let offered = trip(&office.package, date(2027, 1, 20), 12).await?;
    let free = trip(&office.package, date(2027, 1, 25), 2).await?;
    let full = trip(&office.package, date(2027, 1, 26), 2).await?;
    confirmed(&full, None, 1).await?;
    let elsewhere = trip(
        &create!(TourPackage::factory().published() { title: "Cebu Day Tour" }).await?,
        date(2027, 1, 27),
        12,
    )
    .await?;
    confirmed(&office.trip, Some("ana@example.com"), 2).await?;
    office.ask(&app, &offered, json!({})).await.assert_redirect();
    let link = office.link("ana@example.com");

    app.get(&link)
        .await
        .assert_inertia()
        .has_count("other_dates", 1)
        .equals("other_dates.0.id", free.id);

    let choose = async |id: Option<u64>| {
        app.post(&link)
            .json(json!({ "choice": "other_date", "departure_id": id }))
            .await
    };
    choose(None).await.assert_invalid(&["departure_id"]);
    choose(Some(full.id)).await.assert_invalid(&["seats"]);
    choose(Some(elsewhere.id)).await.assert_invalid(&["choice"]);
    choose(Some(office.trip.id)).await.assert_invalid(&["choice"]);
    choose(Some(free.id)).await.assert_redirect();

    assert_eq!(seats::taken_on(&free).await?, Taken { confirmed: 2, held: 0 });
    assert_eq!(seats::taken_on(&offered).await?, Taken::default());
    assert_eq!(status_of(&office.trip).await?, DepartureStatus::Moved);

    Ok(())
}

#[laravel::test]
async fn a_trip_everyone_leaves_is_cancelled(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    let ana = confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    let ben = confirmed(&office.trip, Some("ben@example.com"), 1).await?;
    office.ask(&app, &later, json!({})).await.assert_redirect();

    app.post(office.link("ana@example.com"))
        .json(json!({ "choice": "refund" }))
        .await
        .assert_redirect();
    assert_eq!(fees(&reload(&ana).await?), [Some(0)]);

    // Ben cancels the ordinary way while he is being asked, which costs nothing either...
    app.post(format!("/bookings/{}/cancellation", ben.id))
        .json(json!({ "asked_on": "2027-01-01", "reason": "Changed their mind" }))
        .acting_as(&office.manager)
        .await
        .assert_redirect();
    assert_eq!(fees(&reload(&ben).await?), [Some(0)]);
    assert_eq!(answer_of(&ben).await?.answer, Answer::Cancelled);

    let trip = Departure::find_or_fail(office.trip.id).await?;
    assert_eq!(
        (trip.status, trip.cancellation_reason.as_deref()),
        (DepartureStatus::Cancelled, Some("Rough seas"))
    );

    Ok(())
}

#[laravel::test]
async fn cancelling_a_departure_tells_everyone_and_leaves_them_the_choice(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    let ana = confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    let ben = confirmed(&office.trip, None, 1).await?;
    let held = create!(Booking::factory() { departure: &office.trip }).await?;
    create!(Guest::factory().lead() { booking: &held, last_name: "Cruz", email: "cruz@example.com" }).await?;

    office.cancel_trip(&app, &office.trip).await.assert_redirect();
    assert_eq!(status_of(&office.trip).await?, DepartureStatus::Cancelled);
    assert_eq!(
        office.subjects("ana@example.com"),
        ["Your trip on Monday, January 11, 2027 is cancelled"]
    );
    app.get(format!("/departures/{}/date-change", office.trip.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .has_count("change.answers", 3)
        .equals("change.answers.1.email", Value::Null)
        .equals("change.can_withdraw", false);

    let link = office.link("ana@example.com");
    app.post(&link)
        .json(json!({ "choice": "accept" }))
        .await
        .assert_invalid(&["choice"]);
    app.post(&link)
        .json(json!({ "choice": "other_date", "departure_id": later.id }))
        .await
        .assert_redirect();
    assert_eq!(reload(&ana).await?.departure_id, later.id);

    // A seat nobody confirmed keeps its choice longer than its hold would have lasted...
    app.travel(5.days());
    app.post(office.link("cruz@example.com"))
        .json(json!({ "choice": "other_date", "departure_id": later.id }))
        .await
        .assert_redirect();
    assert_eq!(seats::taken_on(&later).await?, Taken { confirmed: 1, held: 1 });

    office
        .record(&app, &ben, json!({ "choice": "refund" }))
        .await?
        .assert_redirect();
    assert_eq!(fees(&reload(&ben).await?), [Some(0)]);
    assert_eq!(status_of(&office.trip).await?, DepartureStatus::Cancelled);

    Ok(())
}

#[laravel::test]
async fn silence_is_reported_once_and_never_moves_a_booking(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    let ana = confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    office.ask(&app, &later, json!({})).await.assert_redirect();
    let reports = || office.mail.queued::<StaffAlert>().len();

    app.job(CheckDepartures).await.assert_succeeded();
    assert_eq!(reports(), 0);

    app.travel(72.hours());
    for _ in 0..2 {
        app.job(CheckDepartures).await.assert_succeeded();
    }
    assert_eq!(reports(), 1);
    assert_eq!(reload(&ana).await?.departure_id, office.trip.id);
    assert_eq!(seats::taken_on(&later).await?.held, 1, "the seat is still held");

    app.travel_to("2027-01-11T00:00:00Z".parse::<Timestamp>()?);
    app.job(CheckDepartures).await.assert_succeeded();

    let ana = reload(&ana).await?;
    assert_eq!((ana.state(), fees(&ana)), (SeatState::Cancelled, vec![Some(0)]));
    assert_eq!(answer_of(&ana).await?.answer, Answer::NoAnswer);
    assert_eq!(status_of(&office.trip).await?, DepartureStatus::Cancelled);
    assert_eq!(
        office.subjects("ana@example.com").last().unwrap(),
        "Your booking is cancelled"
    );
    assert_eq!(seats::taken_on(&later).await?, Taken::default());

    Ok(())
}

#[laravel::test]
async fn guests_hear_when_the_new_date_is_cancelled_too(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    office.ask(&app, &later, json!({})).await.assert_redirect();

    office.cancel_trip(&app, &later).await.assert_redirect();
    assert_eq!(
        office.subjects("ana@example.com").last().unwrap(),
        "The new date Wednesday, January 20, 2027 is no longer possible"
    );
    let link = office.link("ana@example.com");
    app.get(&link).await.assert_inertia().equals("offer", Value::Null);
    app.post(&link)
        .json(json!({ "choice": "refund" }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn cancelling_a_trip_that_is_moving_asks_the_rest_again(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    let ana = confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    confirmed(&office.trip, Some("ben@example.com"), 1).await?;
    office.ask(&app, &later, json!({})).await.assert_redirect();
    office
        .record(&app, &ana, json!({ "choice": "accept" }))
        .await?
        .assert_redirect();

    office.cancel_trip(&app, &office.trip).await.assert_redirect();

    let changes = DateChange::query().order_by(DateChange::id.asc()).get().await?;
    assert_eq!(changes[0].status, DateChangeStatus::Withdrawn);
    assert_eq!((changes.len(), changes[1].new_departure_id), (2, None));
    assert_eq!(office.subjects("ana@example.com").len(), 2, "she has already moved");
    assert_eq!(seats::taken_on(&later).await?, Taken { confirmed: 1, held: 0 });

    Ok(())
}

#[laravel::test]
async fn a_changed_link_is_refused(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    let ben = confirmed(&office.trip, Some("ben@example.com"), 1).await?;
    office.ask(&app, &later, json!({})).await.assert_redirect();
    let link = office.link("ana@example.com");
    let ana_id = link.split("/date-changes/").nth(1).unwrap().split('?').next().unwrap();
    let forged = link.replace(
        &format!("/date-changes/{ana_id}?"),
        &format!("/date-changes/{}?", answer_of(&ben).await?.id),
    );

    app.get(&forged).await.assert_forbidden();
    app.post(&forged)
        .json(json!({ "choice": "refund" }))
        .await
        .assert_forbidden();
    app.get(link.split('?').next().unwrap()).await.assert_forbidden();

    isla_verde("owner@isla-verde.test").await?;
    app.get(link.replace("//red-carabao.", "//isla-verde."))
        .await
        .assert_forbidden();
    assert_eq!(reload(&ben).await?.state(), SeatState::Confirmed);

    Ok(())
}

#[laravel::test]
async fn a_question_that_was_answered_meanwhile_is_not_emailed(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let booking = confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    let email = create!(GuestEmail::factory() { booking: &booking, kind: GuestEmailKind::DateChange }).await?;

    app.job(app::jobs::SendGuestEmail {
        company_id: app::models::Company::query().first_or_fail().await?.id,
        guest_email_id: email.id,
    })
    .await
    .assert_succeeded();
    office.mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_schedule_never_removes_a_date_guests_were_offered(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let schedule = create!(DepartureSchedule::factory() { tour_package: &office.package }).await?;
    let mut later = trip(&office.package, date(2027, 1, 20), 12).await?;
    update!(later {
        departure_schedule_id: schedule.id,
        status: DepartureStatus::Scheduled
    })
    .await?;
    confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    office.ask(&app, &later, json!({})).await.assert_redirect();

    app.delete(format!("/schedules/{}", schedule.id))
        .acting_as(&office.manager)
        .await
        .assert_redirect();
    assert_eq!(status_of(&later).await?, DepartureStatus::Scheduled);

    Ok(())
}

#[laravel::test]
async fn bad_weather_cancels_every_trip_of_a_day_at_once(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let day = office.trip.departs_on;
    let second = trip(&office.package, day, 12).await?;
    let runs = trip(&office.package, day, 12).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    confirmed(&office.trip, Some("ana@example.com"), 2).await?;
    confirmed(&second, Some("ben@example.com"), 1).await?;
    confirmed(&runs, Some("cruz@example.com"), 1).await?;
    let cancel = async |ids: &[u64]| {
        app.post("/cancelled-days")
            .json(json!({ "day": day, "reason": "The port is closed", "departure_ids": ids }))
            .acting_as(&office.manager)
            .await
    };

    app.get(format!("/cancelled-days/create?day={day}"))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .has_count("trips", 3)
        .equals("trips.0.guests", 2);

    // All of them or none...
    cancel(&[]).await.assert_invalid(&["departure_ids"]);
    cancel(&[office.trip.id, later.id])
        .await
        .assert_invalid(&["departure_ids"]);
    assert_eq!(status_of(&office.trip).await?, DepartureStatus::Confirmed);
    assert!(office.subjects("ana@example.com").is_empty());

    cancel(&[second.id, office.trip.id]).await.assert_redirect();

    for (trip, status) in [
        (&office.trip, DepartureStatus::Cancelled),
        (&second, DepartureStatus::Cancelled),
        (&runs, DepartureStatus::Confirmed),
    ] {
        assert_eq!(status_of(trip).await?, status);
    }

    for address in ["ana@example.com", "ben@example.com"] {
        assert_eq!(
            office.subjects(address),
            ["Your trip on Monday, January 11, 2027 is cancelled"]
        );
    }

    assert!(office.subjects("cruz@example.com").is_empty());
    // Pressed twice...
    cancel(&[second.id, office.trip.id]).await.assert_invalid(&["status"]);
    assert_eq!(office.subjects("ana@example.com").len(), 1);

    Ok(())
}

#[laravel::test]
async fn guests_have_three_days_to_choose_after_a_late_cancellation(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let later = trip(&office.package, date(2027, 1, 20), 12).await?;
    let ana = confirmed(&office.trip, Some("ana@example.com"), 1).await?;
    let ben = confirmed(&office.trip, Some("ben@example.com"), 1).await?;

    // An hour before it leaves...
    let leaves: Timestamp = "2027-01-11T00:00:00Z".parse()?;
    app.travel_to(leaves - 1.hour());
    office.cancel_trip(&app, &office.trip).await.assert_redirect();
    app.travel_to(leaves + 60.hours());
    app.job(CheckDepartures).await.assert_succeeded();
    assert_eq!(answer_of(&ana).await?.answer, Answer::Waiting);
    app.post(office.link("ana@example.com"))
        .json(json!({ "choice": "other_date", "departure_id": later.id }))
        .await
        .assert_redirect();
    assert_eq!(reload(&ana).await?.departure_id, later.id);

    // The office has a day to call the other one...
    app.travel_to(leaves + 72.hours());
    app.job(CheckDepartures).await.assert_succeeded();
    assert_eq!(office.mail.queued::<StaffAlert>().len(), 1);
    assert_eq!(answer_of(&ben).await?.answer, Answer::Waiting);

    app.travel_to(leaves + 96.hours());
    app.job(CheckDepartures).await.assert_succeeded();
    let ben = reload(&ben).await?;
    assert_eq!((ben.state(), fees(&ben)), (SeatState::Cancelled, vec![Some(0)]));

    Ok(())
}
