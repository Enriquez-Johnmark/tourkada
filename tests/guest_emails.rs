use app::jobs::{SendGuestEmail, SendReminders};
use app::mail::GuestMail;
use app::models::{
    AuditAction, AuditLog, Booking, Departure, DepartureStatus, Guest, GuestEmail, GuestEmailKind, GuestEmailStatus,
    TourPackage, User,
};
use app::testing::red_carabao;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines.
struct Office {
    manager: User,
    package: TourPackage,
    mail: MailFake,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "hello@red-carabao.test",
    })
    .await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    Ok(Office {
        manager: create!(User::factory() { name: "Marco" }).await?,
        package: create!(TourPackage::factory().published() {
            title: "Bohol Day Tour",
            meeting_point: "Tagbilaran Pier",
        })
        .await?,
        mail: mail::fake(),
    })
}

impl Office {
    async fn trip(&self, day: Date) -> laravel::Result<Departure> {
        create!(Departure::factory().status(DepartureStatus::Confirmed) {
            tour_package: &self.package,
            departs_on: day,
            decision_on: day,
        })
        .await
    }

    async fn post(&self, app: &Application, path: String, form: Value) -> TestResponse {
        app.post(path).json(form).acting_as(&self.manager).await
    }

    fn recipients(&self) -> Vec<String> {
        let mut recipients: Vec<String> = self
            .mail
            .sent::<GuestMail>()
            .iter()
            .flat_map(|sent| {
                sent.to()
                    .iter()
                    .map(|address| address.email().to_owned())
                    .collect::<Vec<_>>()
            })
            .collect();
        recipients.sort();

        recipients
    }
}

/// A confirmed booking whose lead guest has this name and address.
async fn confirmed(trip: &Departure, name: &str, email: Option<&str>) -> laravel::Result<Booking> {
    let booking = create!(Booking::factory() { departure: trip }).await?;
    create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: name,
        last_name: "Reyes",
        email: email,
    })
    .await?;

    Ok(booking)
}

async fn emails() -> laravel::Result<Vec<GuestEmail>> {
    GuestEmail::query().order_by(GuestEmail::id.asc()).get().await
}

#[laravel::test]
async fn a_confirmation_has_what_the_guest_needs_and_is_kept(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 2)).await?;
    let mut booking = confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    update!(booking {
        booking_terms: "Bring a hat."
    })
    .await?;
    let path = format!("/bookings/{}/confirmation-email", booking.id);

    office.post(&app, path.clone(), json!({})).await.assert_redirect();
    office.mail.assert_sent_where::<GuestMail>(|sent| {
        let html = sent.html().unwrap_or_default();

        sent.has_to("ana@example.com")
            && sent.subject() == format!("Your booking {} is confirmed", booking.reference)
            && html.contains(&format!("/my-ticket/{}?", booking.id))
            && [
                "Hi Ana",
                "Tuesday, February 2, 2027, 8:00 AM",
                "Tagbilaran Pier",
                "₱2,500.00",
                "Bring a hat.",
            ]
            .iter()
            .all(|text| html.contains(text))
            && sent
                .reply_to()
                .iter()
                .any(|address| address.email() == "hello@red-carabao.test")
    });

    let [email] = emails().await?.try_into().unwrap();
    assert_eq!(email.status, GuestEmailStatus::Sent);
    assert_eq!(email.created_by, Some(office.manager.id));

    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .has_count("emails", 1)
        .equals("recipient", "ana@example.com");

    // A second one only when the Manager says so...
    office
        .post(&app, path.clone(), json!({}))
        .await
        .assert_invalid(&["status"]);
    office
        .post(&app, path, json!({ "again": true }))
        .await
        .assert_redirect();
    office.mail.assert_sent_times::<GuestMail>(2);

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::GuestEmailed);
    assert!(
        !format!("{entry:?}").contains("ana@example.com"),
        "addresses stay out of the audit log"
    );

    Ok(())
}

#[laravel::test]
async fn a_whole_departure_gets_confirmations_except_who_cannot(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 2)).await?;
    let ana = confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    let ben = confirmed(&trip, "Ben", Some("ben@example.com")).await?;
    let cely = confirmed(&trip, "Cely", None).await?;
    let held = create!(Booking::factory() { departure: &trip }).await?;
    create!(Guest::factory().lead() { booking: &held, email: "held@example.com" }).await?;

    // An agent's customer without an address is reached through the agent...
    let agent = create!(User::factory().agent() { email: "agent@example.com" }).await?;
    let dina = confirmed(&trip, "Dina", None).await?;
    let mut dina = dina;
    update!(dina { agent_id: agent.id }).await?;

    let path = format!("/departures/{}/confirmation-emails", trip.id);
    let ids = [ana.id, ben.id, cely.id, dina.id, held.id];
    office
        .post(&app, path.clone(), json!({ "booking_ids": ids }))
        .await
        .assert_redirect();
    assert_eq!(
        office.recipients(),
        ["agent@example.com", "ana@example.com", "ben@example.com"]
    );

    // Nobody gets it twice by accident...
    office
        .post(&app, path.clone(), json!({ "booking_ids": ids }))
        .await
        .assert_redirect();
    assert_eq!(office.recipients().len(), 3);
    assert_eq!(emails().await?.len(), 3);

    app.get(format!("/departures/{}/emails", trip.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .component("departures/Emails")
        .has_count("bookings", 5)
        .equals("bookings.2.recipient", Value::Null)
        .has("bookings.0.confirmation_sent_at");

    // A booking of another departure can't slip in...
    let other = confirmed(&office.trip(date(2027, 3, 2)).await?, "Eli", Some("eli@example.com")).await?;
    office
        .post(&app, path, json!({ "booking_ids": [ana.id, other.id] }))
        .await
        .assert_invalid(&["booking_ids"]);

    Ok(())
}

#[laravel::test]
async fn a_message_goes_to_each_booking_on_its_own(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 2)).await?;
    let ana = confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    let ben = confirmed(&trip, "Ben", Some("ben@example.com")).await?;
    confirmed(&trip, "Cely", Some("cely@example.com")).await?;

    office
        .post(
            &app,
            format!("/departures/{}/messages", trip.id),
            json!({
                "booking_ids": [ana.id, ben.id],
                "subject": "What to bring",
                "message": "Bring a towel.\n\n<script>alert(1)</script>",
            }),
        )
        .await
        .assert_redirect();

    let sent = office.mail.sent::<GuestMail>();
    assert_eq!(sent.len(), 2);

    for (email, (own, other)) in sent.iter().zip([
        ("ana@example.com", "ben@example.com"),
        ("ben@example.com", "ana@example.com"),
    ]) {
        assert_eq!(email.to().len(), 1);
        assert!(email.has_to(own) && !email.html().unwrap().contains(other));
        assert!(email.html().unwrap().contains("Bring a towel."));
        assert!(!email.html().unwrap().contains("<script>"));
    }

    Ok(())
}

#[laravel::test]
async fn guests_are_reminded_once_when_their_trip_is_near(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 1, 4)).await?;
    confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    let gone = confirmed(&trip, "Ben", Some("ben@example.com")).await?;
    let mut ben = Guest::query()
        .filter(Guest::booking_id.eq(gone.id))
        .first_or_fail()
        .await?;
    update!(ben {
        cancelled_at: laravel::now(),
        cancellation_reason: "Ill"
    })
    .await?;
    let held = create!(Booking::factory() { departure: &trip }).await?;
    create!(Guest::factory().lead() { booking: &held, email: "held@example.com" }).await?;

    // A day too early, and a trip that may still be cancelled because too few people booked...
    confirmed(&office.trip(date(2027, 1, 5)).await?, "Cely", Some("cely@example.com")).await?;
    let mut undecided = office.trip(date(2027, 1, 3)).await?;
    update!(undecided {
        status: DepartureStatus::Scheduled,
        min_pax: 2
    })
    .await?;
    confirmed(&undecided, "Dina", Some("dina@example.com")).await?;

    app.job(SendReminders).await.assert_succeeded();
    assert_eq!(office.recipients(), ["ana@example.com"]);
    office
        .mail
        .assert_sent_where::<GuestMail>(|sent| sent.subject() == "Your trip is on Monday, January 4, 2027");

    app.travel(3.hours());
    app.job(SendReminders).await.assert_succeeded();
    assert_eq!(office.recipients().len(), 1);

    // It reaches its minimum, so it will run...
    confirmed(&undecided, "Eli", Some("eli@example.com")).await?;
    app.job(SendReminders).await.assert_succeeded();
    assert_eq!(
        office.recipients(),
        ["ana@example.com", "dina@example.com", "eli@example.com"]
    );

    Ok(())
}

#[laravel::test]
async fn an_email_that_is_no_longer_true_is_not_sent(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 2)).await?;
    let booking = confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    let email = create!(GuestEmail::factory() { booking: &booking, kind: GuestEmailKind::Confirmation }).await?;
    office
        .post(
            &app,
            format!("/bookings/{}/cancellation", booking.id),
            json!({ "asked_on": "2027-01-01", "reason": "Ill" }),
        )
        .await
        .assert_redirect();

    let company_id = red_carabao_id().await?;
    app.job(SendGuestEmail {
        company_id,
        guest_email_id: email.id,
    })
    .await
    .assert_succeeded();
    let sent = office.mail.sent::<GuestMail>();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].subject(),
        format!("Your booking {} is cancelled", booking.reference)
    );
    assert_eq!(emails().await?[0].status, GuestEmailStatus::Skipped);

    Ok(())
}

#[laravel::test]
async fn a_failed_email_is_shown_and_can_be_sent_again(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 2)).await?;
    let booking = confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    let email = create!(GuestEmail::factory().failed() { booking: &booking, recipient: "old@example.com" }).await?;

    app.get("/bookings")
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("failed_emails", 1);
    app.get("/emails?show=failed")
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .component("emails/Index")
        .has_count("emails.data", 1);

    let retry = format!("/emails/{}/retry", email.id);
    office.post(&app, retry.clone(), json!({})).await.assert_redirect();
    assert_eq!(
        office.recipients(),
        ["ana@example.com"],
        "to the address the guest has now"
    );
    assert_eq!(emails().await?[0].status, GuestEmailStatus::Sent);

    office.post(&app, retry, json!({})).await.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn an_address_that_never_works_ends_as_failed(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 2)).await?;
    let booking = confirmed(&trip, "Ana", Some("not an address")).await?;

    office
        .post(&app, format!("/bookings/{}/confirmation-email", booking.id), json!({}))
        .await;
    assert_eq!(emails().await?[0].status, GuestEmailStatus::Failed);

    Ok(())
}

#[laravel::test]
async fn guests_hear_what_changed_about_a_trip_they_booked(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let path = format!("/packages/{}", office.package.id);
    let mut form = json!({
        "title": "Bohol Day Tour",
        "slug": office.package.slug,
        "summary": office.package.summary,
        "itinerary": [{ "title": "Arrival", "description": "Pick-up at the pier." }],
        "inclusions": ["Lunch"],
        "meeting_point": "Panglao Airport",
        "departure_time": "08:00",
        "base_price_centavos": 350_000,
        "downpayment_type": "percent",
        "downpayment_percent": 30,
        "non_refundable_centavos": 0,
        "min_pax": 4,
        "max_pax": 12,
        "booking_cutoff_hours": 24,
        "decision_days": 7,
    });
    let put = async |form: &Value| app.put(&path).json(form.clone()).acting_as(&office.manager).await;

    let past = office.trip(date(2026, 12, 2)).await?;
    confirmed(&past, "Ben", Some("ben@example.com")).await?;

    // Everyone who booked has travelled, so there is nobody to tell...
    put(&form).await.assert_redirect();

    let trip = office.trip(date(2027, 2, 2)).await?;
    confirmed(&trip, "Ana", Some("ana@example.com")).await?;

    // None of these change the trip that they booked...
    form["base_price_centavos"] = 400_000.into();
    form["activity_level"] = "light".into();
    form["highlights"] = json!(["Sunrise over the hills"]);
    form["not_for"] = json!(["Children under 7"]);
    put(&form).await.assert_redirect();
    office.mail.assert_nothing_sent();

    form["meeting_point"] = "Tagbilaran Pier".into();
    put(&form).await.assert_invalid(&["change_note"]);

    form["change_note"] = "We now meet at the pier.".into();
    put(&form).await.assert_redirect();
    assert_eq!(office.recipients(), ["ana@example.com"]);
    office.mail.assert_sent_where::<GuestMail>(|sent| {
        sent.html()
            .is_some_and(|html| html.contains("We now meet at the pier."))
    });

    form["itinerary"][0]["description"] = "Pick-up at the pier!".into();
    form["is_wording_only"] = true.into();
    put(&form).await.assert_redirect();
    office.mail.assert_sent_times::<GuestMail>(1);

    // A meal more or a new stop is a change too, but not a stop that only lies better on the map...
    form["is_wording_only"] = false.into();
    form["change_note"] = Value::Null;
    form["itinerary"][0]["meals"] = json!(["lunch"]);
    put(&form).await.assert_invalid(&["change_note"]);
    form["itinerary"][0]["stops"] = json!([{ "name": "Anda", "latitude": 9.7, "longitude": 124.5 }]);
    form["change_note"] = "We have lunch in Anda.".into();
    put(&form).await.assert_redirect();
    office.mail.assert_sent_times::<GuestMail>(2);

    form["change_note"] = Value::Null;
    form["itinerary"][0]["stops"][0]["latitude"] = 9.746.into();
    put(&form).await.assert_redirect();
    form["itinerary"][0]["stops"][0]["name"] = "Anda Beach".into();
    put(&form).await.assert_invalid(&["change_note"]);
    office.mail.assert_sent_times::<GuestMail>(2);

    Ok(())
}

async fn red_carabao_id() -> laravel::Result<u64> {
    Ok(app::tenancy::company().await?.id)
}

#[laravel::test]
async fn a_cancelled_guest_hears_what_it_costs(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let trip = office.trip(date(2027, 2, 2)).await?;
    let booking = confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    let friend =
        create!(Guest::factory().confirmed() { booking: &booking, first_name: "Ben", last_name: "Cruz" }).await?;

    office
        .post(
            &app,
            format!("/bookings/{}/guests/{}/cancellation", booking.id, friend.id),
            json!({ "asked_on": "2027-01-01", "reason": "Broke a leg" }),
        )
        .await
        .assert_valid(&[]);
    office
        .post(
            &app,
            format!("/bookings/{}/cancellation", booking.id),
            json!({ "asked_on": "2027-01-01", "reason": "Broke a leg" }),
        )
        .await
        .assert_valid(&[]);

    let sent = office.mail.sent::<GuestMail>();
    let subjects: Vec<&str> = sent.iter().map(|mail| mail.subject()).collect();
    assert_eq!(
        subjects,
        [
            format!("Your booking {} has fewer guests now", booking.reference),
            format!("Your booking {} is cancelled", booking.reference),
        ]
    );
    let [first, last] = [&sent[0], &sent[1]].map(|mail| mail.html().unwrap());
    assert!(first.contains("Ben Cruz") && !first.contains("Ana Reyes,"), "{first}");
    assert!(last.contains("Ana Reyes") && !last.contains("Ben Cruz"), "{last}");
    assert!(
        last.contains("Cancellation fee: ₱2,500.00") && last.contains("₱5,000.00 is left to pay"),
        "{last}"
    );
    // The office's own words stay in the office...
    assert!(!first.contains("Broke a leg") && !last.contains("Broke a leg"));

    Ok(())
}

#[laravel::test]
async fn guests_are_invited_once_when_they_are_back(app: Application) -> laravel::Result<()> {
    let mut office = office(&app).await?;
    let trip = office.trip(date(2027, 1, 1)).await?;
    confirmed(&trip, "Ana", Some("ana@example.com")).await?;
    let absent = confirmed(&trip, "Ben", Some("ben@example.com")).await?;
    let mut ben = Guest::query()
        .filter(Guest::booking_id.eq(absent.id))
        .first_or_fail()
        .await?;
    update!(ben {
        no_show_at: laravel::now()
    })
    .await?;
    confirmed(&office.trip(date(2027, 1, 2)).await?, "Cely", Some("cely@example.com")).await?;
    update!(office.package { arrival_time: "17:30" }).await?;
    let invitations = || {
        office
            .mail
            .sent::<GuestMail>()
            .iter()
            .filter(|mail| mail.subject() == "Thank you for joining Bohol Day Tour")
            .count()
    };

    // 17:35 in the Philippines, but the company wrote nothing yet...
    app.travel_to("2027-01-01T09:35:00Z".parse::<Timestamp>()?);
    app.job(SendReminders).await.assert_succeeded();
    assert_eq!(invitations(), 0);

    update!(office.package { after_trip_message: "We meet at 7 at the Buzzz Cafe." }).await?;
    app.travel_to("2027-01-01T09:25:00Z".parse::<Timestamp>()?);
    app.job(SendReminders).await.assert_succeeded();
    assert_eq!(invitations(), 0, "they are still on the road");

    app.travel_to("2027-01-01T09:35:00Z".parse::<Timestamp>()?);
    app.job(SendReminders).await.assert_succeeded();
    app.job(SendReminders).await.assert_succeeded();
    assert_eq!(invitations(), 1);
    office.mail.assert_sent_where::<GuestMail>(|mail| {
        mail.has_to("ana@example.com") && mail.html().unwrap().contains("We meet at 7 at the Buzzz Cafe.")
    });

    Ok(())
}
