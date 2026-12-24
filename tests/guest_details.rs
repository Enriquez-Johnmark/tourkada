use app::actions::audit;
use app::jobs::DeleteOldGuestDetails;
use app::models::{
    AuditAction, AuditLog, BirthDate, Booking, CancellationRequest, Company, Conversation, ConversationMessage,
    DateWish, Departure, DepartureStatus, DiscountRequest, Guest, GuestEmail, GuestEmailStatus, MessageKind,
    MoveRequest, Payment, PaymentStatus, Review, Subscriber, User, WaitingListEntry,
};
use app::tenancy::{self, Tenant};
use app::testing::{isla_verde, red_carabao};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde_json::json;

const PAGE: &str = "/settings/guest-details";

struct Office {
    company: Company,
    ana: User,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    let company = red_carabao().await?;
    app.travel_to("2027-06-01T02:00:00Z".parse::<Timestamp>()?);

    Ok(Office {
        company,
        ana: User::factory().admin().create().await?,
    })
}

struct Trip {
    booking: Booking,
    lead: Guest,
    friend: Guest,
}

/// A booking for Hannah and her friend Leo, who has his own address.
async fn trip(departs_on: Date) -> laravel::Result<Trip> {
    let departure = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        departs_on: departs_on,
        decision_on: departs_on,
    })
    .await?;
    let booking = create!(Booking::factory() {
        departure: &departure,
        emergency_contact_name: "Rosa Weiss",
        emergency_contact_number: "+49 151 0000001",
        guest_request: "Allergic to shrimp",
        office_note: "Owes us from last year",
    })
    .await?;
    let lead = create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "Hannah",
        last_name: "Weiss",
        email: "Hannah@Example.com",
        birthday: BirthDate(date(1984, 6, 12)),
        address: "12 Mabini Street",
        contact_number: "+49 151 0000002",
        whatsapp_number: "+49 151 0000003",
        nationality: "DE",
        price_centavos: 150_000,
    })
    .await?;
    let friend = create!(Guest::factory().confirmed() {
        booking: &booking,
        first_name: "Leo",
        last_name: "Braun",
        email: "leo@example.com",
    })
    .await?;

    Ok(Trip { booking, lead, friend })
}

async fn conversation(reference: &str, email: &str) -> laravel::Result<Conversation> {
    let conversation = create!(Conversation::factory() {
        name: "Hannah Weiss",
        email: email,
        subject: "Can we bring a dog?",
        booking_reference: reference,
    })
    .await?;
    create!(ConversationMessage::factory() { conversation: &conversation, body: "She is small.", kind: MessageKind::Customer, email_status: None::<GuestEmailStatus> }).await?;
    create!(ConversationMessage::factory() {
        conversation: &conversation,
        kind: MessageKind::Note,
        email_status: None::<GuestEmailStatus>,
        body: "Sounds difficult",
    })
    .await?;

    Ok(conversation)
}

async fn delete(app: &Application, user: &User, search: &str) -> TestResponse {
    app.delete(PAGE).acting_as(user).json(json!({ "search": search })).await
}

/// Every table as text, the way someone with the database would read it.
async fn everything() -> laravel::Result<String> {
    let rows = db::transaction(async |tx| {
        tx.query(
            "SELECT concat(
                (SELECT json_agg(t) FROM guests t), (SELECT json_agg(t) FROM bookings t),
                (SELECT json_agg(t) FROM guest_emails t), (SELECT json_agg(t) FROM conversations t),
                (SELECT json_agg(t) FROM conversation_messages t), (SELECT json_agg(t) FROM cancellation_requests t),
                (SELECT json_agg(t) FROM move_requests t), (SELECT json_agg(t) FROM discount_requests t),
                (SELECT json_agg(t) FROM reviews t), (SELECT json_agg(t) FROM payments t),
                (SELECT json_agg(t) FROM waiting_list_entries t),
                (SELECT json_agg(t) FROM audit_logs t)
             ) AS text",
        )
        .select()
        .await
    })
    .await?;

    rows[0].try_get("text")
}

#[laravel::test]
async fn the_database_keeps_the_most_private_details_encrypted(app: Application) -> laravel::Result<()> {
    office(&app).await?;
    let Trip { booking, lead, .. } = trip(date(2027, 7, 1)).await?;

    let text = everything().await?;
    for private in ["1984-06-12", "Mabini", "Rosa", "0000001"] {
        assert!(!text.contains(private), "{private}");
    }

    let lead = Guest::find_or_fail(lead.id).await?;
    assert_eq!(lead.birthday.as_deref(), Some(&BirthDate(date(1984, 6, 12))));
    assert_eq!(lead.address.as_deref().map(String::as_str), Some("12 Mabini Street"));
    let booking = Booking::find_or_fail(booking.id).await?;
    assert_eq!(
        booking.emergency_contact_name.as_deref().map(String::as_str),
        Some("Rosa Weiss")
    );

    Ok(())
}

#[laravel::test]
async fn an_admin_finds_and_downloads_what_is_kept_about_a_guest(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let Trip { booking, .. } = trip(date(2027, 5, 1)).await?;
    create!(GuestEmail::factory() { booking: &booking, subject: "See you soon" }).await?;
    create!(Review::factory() { booking: &booking, body: "Green hills" }).await?;
    create!(Payment::factory().accepted() { booking: &booking, reference: "9012 345" }).await?;
    let theirs = conversation(&booking.reference, "hannah@example.com").await?;
    let stranger = conversation(&booking.reference, "someone@example.com").await?;
    let page = async |search: &str| app.get(format!("{PAGE}?search={search}")).acting_as(&office.ana).await;

    app.get(PAGE)
        .acting_as(&office.ana)
        .await
        .assert_inertia()
        .component("settings/GuestDetails")
        .has_count("bookings", 0)
        .has_count("conversations", 0);

    page("hannah@example.com")
        .await
        .assert_inertia()
        .has_count("bookings", 1)
        .equals("bookings.0.guests", json!(["Hannah Weiss", "Leo Braun"]))
        .has_count("conversations", 1);
    // A friend finds only their own details...
    page("leo@example.com")
        .await
        .assert_inertia()
        .equals("bookings.0.guests", json!(["Leo Braun"]))
        .has_count("conversations", 0);
    // Someone else may have typed this reference, so their conversation isn't part of it...
    page(&booking.reference.to_lowercase())
        .await
        .assert_inertia()
        .has_count("conversations", 1)
        .equals("conversations.0.id", theirs.id);
    page("nobody@example.com")
        .await
        .assert_inertia()
        .has_count("bookings", 0);

    let sheet = app
        .get(format!("{PAGE}/download?search=hannah@example.com"))
        .acting_as(&office.ana)
        .await
        .assert_ok()
        .text();
    for kept in [
        "1984-06-12",
        "12 Mabini Street",
        "Rosa Weiss",
        "PHP 1500.00",
        "See you soon",
        "Green hills",
        "PHP 1000.00 by GCash on 2026-12-01, number 9012 345",
        "She is small.",
        "Leo Braun",
    ] {
        assert!(sheet.contains(kept), "{kept}");
    }
    assert!(!sheet.contains("Sounds difficult"));
    assert!(!sheet.contains(&stranger.reference));

    let friend = app
        .get(format!("{PAGE}/download?search=leo@example.com"))
        .acting_as(&office.ana)
        .await
        .text();
    assert!(friend.contains("Leo Braun"));
    for private in ["Hannah", "Rosa", "See you soon", "Green hills", "9012 345"] {
        assert!(!friend.contains(private), "{private}");
    }

    let recorded = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::GuestDetailsExported))
        .count()
        .await?;
    assert_eq!(recorded, 3);

    Ok(())
}

#[laravel::test]
async fn deleting_leaves_the_booking_but_nothing_about_the_guests(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let Trip { booking, lead, .. } = trip(date(2027, 5, 1)).await?;
    let agent = User::factory().agent().create().await?;
    create!(GuestEmail::factory() { booking: &booking, message: "Dear Hannah" }).await?;
    create!(CancellationRequest::factory() { booking: &booking, reason: "Hannah is ill" }).await?;
    create!(Review::factory() { booking: &booking, author: "Hannah", body: "Leo loved it" }).await?;
    create!(MoveRequest::factory() { booking: &booking, note: "Hannah works then" }).await?;
    create!(DiscountRequest::factory() { booking: &booking, agent: &agent, reason: "Hannah is a friend" }).await?;
    conversation(&booking.reference, "hannah@example.com").await?;

    // Change a name and cancel a guest, so the history holds a name and a reason...
    app.put(format!("/bookings/{}/guests/{}", booking.id, lead.id))
        .acting_as(&office.ana)
        .json(json!({ "first_name": "Hanna", "last_name": "Weiss", "email": "hannah@example.com" }))
        .await
        .assert_valid(&[]);
    assert!(everything().await?.contains("Hanna Weiss"));

    delete(&app, &office.ana, "hannah@example.com")
        .await
        .assert_redirect_to(PAGE);

    let text = everything().await?;
    for private in [
        "Hanna",
        "Weiss",
        "Leo",
        "Braun",
        "hannah@",
        "leo@",
        "0000002",
        "0000003",
        "bring a dog",
        "small",
        "difficult",
    ] {
        assert!(!text.contains(private), "{private}");
    }

    let booking = Booking::find_or_fail(booking.id).await?;
    let lead = Guest::find_or_fail(lead.id).await?;
    assert!(booking.guest_details_deleted_at.is_some());
    assert!(booking.emergency_contact_name.is_none() && booking.emergency_contact_number.is_none());
    assert!(booking.guest_request.is_none() && booking.office_note.is_none());
    assert!(lead.birthday.is_none() && lead.address.is_none());
    assert!(lead.confirmed_at.is_some());
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::GuestDetailsDeleted))
        .sole()
        .await?;
    assert_eq!(entry.after, Some(json!({ "guests": 2 })));

    // The booking still opens, and there is nothing left to delete...
    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&office.ana)
        .await
        .assert_ok();
    delete(&app, &office.ana, &booking.reference)
        .await
        .assert_invalid(&["search"]);

    Ok(())
}

#[laravel::test]
async fn a_friend_is_deleted_without_the_others(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let Trip { booking, lead, friend } = trip(date(2027, 5, 1)).await?;
    create!(GuestEmail::factory() { booking: &booking }).await?;

    delete(&app, &office.ana, "LEO@example.com").await.assert_valid(&[]);

    assert_eq!(Guest::find_or_fail(friend.id).await?.name(), None);
    assert_eq!(
        Guest::find_or_fail(lead.id).await?.name().as_deref(),
        Some("Hannah Weiss")
    );
    let booking = Booking::find_or_fail(booking.id).await?;
    assert!(booking.guest_details_deleted_at.is_none() && booking.emergency_contact_name.is_some());
    assert_eq!(GuestEmail::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_trip_to_come_keeps_its_details_until_it_is_cancelled(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    // The trip leaves today, so it isn't over...
    let Trip { booking, lead, .. } = trip(date(2027, 6, 1)).await?;

    delete(&app, &office.ana, "hannah@example.com")
        .await
        .assert_invalid(&["search"]);
    assert!(Guest::find_or_fail(lead.id).await?.first_name.is_some());

    for mut guest in Guest::query().filter(Guest::booking_id.eq(booking.id)).get().await? {
        update!(guest {
            confirmed_at: None::<Timestamp>,
            cancelled_at: laravel::now(),
            cancellation_reason: "Hannah is ill",
        })
        .await?;
    }
    delete(&app, &office.ana, "hannah@example.com").await.assert_valid(&[]);
    assert!(!everything().await?.contains("Hannah"));

    Ok(())
}

#[laravel::test]
async fn details_go_by_themselves_once_the_company_chose_a_time(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let old = trip(date(2026, 5, 31)).await?;
    let newer = trip(date(2026, 6, 1)).await?;
    let mut talk = conversation(&old.booking.reference, "hannah@example.com").await?;
    update!(talk {
        last_message_at: "2026-05-01T02:00:00Z".parse::<Timestamp>()?
    })
    .await?;
    let recent = conversation(&newer.booking.reference, "hannah@example.com").await?;
    let fresh = async |guest: &Guest| Guest::find_or_fail(guest.id).await;

    app.job(DeleteOldGuestDetails).await.assert_succeeded();
    assert!(fresh(&old.lead).await?.first_name.is_some());

    let mut company = office.company;
    update!(company {
        guest_details_months: 12
    })
    .await?;
    app.job(DeleteOldGuestDetails).await.assert_succeeded();

    assert!(fresh(&old.lead).await?.first_name.is_none());
    assert!(fresh(&newer.lead).await?.first_name.is_some());
    let left: Vec<u64> = Conversation::query().get().await?.iter().map(|talk| talk.id).collect();
    assert_eq!(left, [recent.id]);

    Ok(())
}

#[laravel::test]
async fn another_company_is_never_searched_or_deleted(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let other = isla_verde("liza@example.com").await?;
    let mut company = office.company.clone();
    update!(company {
        guest_details_months: 12
    })
    .await?;

    app.get(format!("{PAGE}?search={}", other.booking.reference))
        .acting_as(&office.ana)
        .await
        .assert_inertia()
        .has_count("bookings", 0)
        .has_count("conversations", 0);
    delete(&app, &office.ana, &other.booking.reference)
        .await
        .assert_invalid(&["search"]);

    app.travel_to("2047-06-01T02:00:00Z".parse::<Timestamp>()?);
    app.job(DeleteOldGuestDetails).await.assert_succeeded();
    assert!(Guest::find_or_fail(other.guest.id).await?.first_name.is_some());
    assert_eq!(Conversation::query().count().await?, 1);

    // Not even the function that clears the history reaches another company...
    let booking = i64::try_from(other.booking.id)?;
    tenancy::within(Tenant::Company(other.company.id), async || {
        audit::changed(
            None,
            AuditAction::GuestAdded,
            &other.booking,
            None,
            json!({ "guest": "Isla" }),
        )
        .await
    })
    .await?;
    let forget = async |company| {
        tenancy::within(Tenant::Company(company), async || {
            db::transaction(async |tx| {
                tx.query("SELECT forget_guests_in_history($1)")
                    .bind(booking)
                    .statement()
                    .await
            })
            .await
        })
        .await?;

        Ok::<_, laravel::Error>(everything().await?.contains("Isla\""))
    };
    assert!(forget(office.company.id).await?);
    assert!(!forget(other.company.id).await?);

    Ok(())
}

#[laravel::test]
async fn the_time_to_keep_details_is_between_one_and_ten_years(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let save = async |months| {
        app.put("/settings/guest-details")
            .acting_as(&office.ana)
            .json(json!({ "guest_details_months": months }))
            .await
    };

    save(json!(6)).await.assert_invalid(&["guest_details_months"]);
    save(json!(121)).await.assert_invalid(&["guest_details_months"]);
    save(json!(24)).await.assert_valid(&[]);
    assert_eq!(
        Company::find_or_fail(office.company.id).await?.guest_details_months,
        Some(24)
    );
    save(json!(null)).await.assert_valid(&[]);
    assert_eq!(
        Company::find_or_fail(office.company.id).await?.guest_details_months,
        None
    );

    Ok(())
}

#[laravel::test]
async fn deleting_reaches_what_the_customer_and_the_office_typed_elsewhere(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let departure =
        create!(Departure::factory().status(DepartureStatus::Confirmed) { departs_on: date(2027, 6, 20), decision_on: date(2027, 6, 10), min_pax: 1, capacity: 1 })
            .await?;
    app.post(format!("/departures/{}/bookings", departure.id))
        .acting_as(&office.ana)
        .json(json!({
            "source": "phone",
            "seats": [{ "rate_name": null, "count": 2 }],
            "contact_number": "+49 151 0000002",
            "status": "confirmed",
            "first_name": "Hannah",
            "last_name": "Weiss",
            "email": "hannah@example.com",
            "over_capacity_reason": "Hannah brings a child",
        }))
        .await
        .assert_valid(&[]);
    let booking = Booking::query().sole().await?;
    let agent = User::factory().agent().create().await?;
    create!(CancellationRequest::factory() { booking: &booking, dismissal_reason: "Hannah called back" }).await?;
    create!(MoveRequest::factory() { booking: &booking, refusal_reason: "Hannah can't" }).await?;
    create!(DiscountRequest::factory() { booking: &booking, agent: &agent, refusal_reason: "Hannah pays" }).await?;
    create!(Payment::factory() {
        booking: &booking,
        status: PaymentStatus::Refused,
        reference: "HANNAH-1",
        reference_key: "gcash:HANNAH1",
        refusal_reason: "Hannah sent it to someone else",
    })
    .await?;
    // What the customer did themselves came from their own connection...
    laravel::context::add_hidden(audit::IP_ADDRESS, "203.0.113.7");
    audit::changed(
        None,
        AuditAction::GuestUpdated,
        &booking,
        Some(json!({ "email": "hannah@example.com" })),
        json!({ "email": "weiss@example.com" }),
    )
    .await?;
    let text = everything().await?;
    assert!(text.contains("203.0.113.7") && text.contains("Hannah brings a child"));

    app.travel_to("2027-07-01T02:00:00Z".parse::<Timestamp>()?);
    delete(&app, &office.ana, "hannah@example.com").await.assert_valid(&[]);

    let text = everything().await?;
    for private in ["Hannah", "hannah@", "HANNAH", "Weiss", "weiss@", "203.0.113.7"] {
        assert!(!text.contains(private), "{private}");
    }

    // Who on the staff did what, and from where, stays...
    let created = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::BookingCreated))
        .sole()
        .await?;
    assert_eq!(created.actor_id, Some(office.ana.id));
    assert!(created.ip_address.is_some());

    Ok(())
}

#[laravel::test]
async fn a_review_stays_until_the_guest_asks(app: Application) -> laravel::Result<()> {
    let mut office = office(&app).await?;
    update!(office.company { guest_details_months: 12 }).await?;
    let Trip { booking, .. } = trip(date(2027, 5, 1)).await?;
    create!(Review::factory() { booking: &booking, author: "Hannah" }).await?;

    // A friend asks only about their own details...
    delete(&app, &office.ana, "leo@example.com").await.assert_valid(&[]);
    assert_eq!(Review::query().count().await?, 1);

    // The guest wrote it for everyone to read, so it outlives the details of the booking...
    app.travel(400.days());
    app.job(DeleteOldGuestDetails).await.assert_succeeded();
    assert!(
        Booking::find_or_fail(booking.id)
            .await?
            .guest_details_deleted_at
            .is_some()
    );
    assert_eq!(Review::query().count().await?, 1);

    // ...and by then only the reference still finds it.
    app.get(format!("{PAGE}?search={}", booking.reference))
        .acting_as(&office.ana)
        .await
        .assert_inertia()
        .equals("bookings.0.has_review", true);
    delete(&app, &office.ana, &booking.reference).await.assert_valid(&[]);
    assert_eq!(Review::query().count().await?, 0);
    delete(&app, &office.ana, &booking.reference)
        .await
        .assert_invalid(&["search"]);

    Ok(())
}

#[laravel::test]
async fn someone_who_never_booked_can_be_forgotten(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    create!(WaitingListEntry::factory() { email: "rosa@example.com" }).await?;
    create!(DateWish::factory() { email: "rosa@example.com" }).await?;
    create!(Subscriber::factory() { email: "rosa@example.com" }).await?;

    app.get("/settings/guest-details?search=Rosa@example.com")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("waiting", 1)
        .has_count("wishes", 1)
        .equals("gets_news", true);
    let sheet = app
        .get("/settings/guest-details/download?search=rosa@example.com")
        .acting_as(&admin)
        .await
        .text();
    assert!(
        sheet.contains(r#""News by email","Email","rosa@example.com""#),
        "{sheet}"
    );
    assert!(sheet.contains(r#""Wants to hear about a date","Email","rosa@example.com""#));
    app.delete("/settings/guest-details")
        .acting_as(&admin)
        .json(json!({ "search": "Rosa@example.com" }))
        .await
        .assert_redirect();
    assert_eq!(WaitingListEntry::query().count().await?, 0);
    assert_eq!(DateWish::query().count().await?, 0);
    assert_eq!(Subscriber::query().count().await?, 0);

    Ok(())
}
