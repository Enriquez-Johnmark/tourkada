use laravel::db::{self, Condition};
use laravel::model::update;
use laravel::prelude::*;

use laravel::time::civil::Date;
use serde_json::json;

use crate::actions::bookings::{guest_label, lock};
use crate::actions::{
    audit, conversations, date_wishes, gift_vouchers, news, payments, reviews, trip_reports, waiting_list,
};
use crate::http::handlers::public::my_bookings::tidy;
use crate::models::{
    AuditAction, BirthDate, Booking, CancellationRequest, Conversation, ConversationMessage, DateWish, Departure,
    DepartureStatus, DiscountRequest, GiftVoucher, GiftVoucherStatus, Guest, GuestEmail, MessageKind, MoveRequest,
    Payment, PaymentKind, PaymentStatus, SeatState, Subscriber, User, WaitingListEntry, Waiver,
};
use crate::{csv, philippine_time, tenancy};

/// What stands where a person's own words were, in columns that can't be empty.
pub const DELETED: &str = "Deleted with the guest's details";

/// Everything that belongs to one person.
#[derive(Default)]
pub struct Found {
    /// Each has its guests, departure and package.
    pub bookings: Vec<Booking>,
    pub conversations: Vec<Conversation>,
    /// Lists they wait on, each with its departure and package. Only an address finds them.
    pub waiting: Vec<WaitingListEntry>,
    /// Trips whose first date they want to hear about, each with its package. Only an address finds them.
    pub wishes: Vec<DateWish>,
    /// Who gets the news. Only an address finds them.
    pub subscribers: Vec<Subscriber>,
    /// Gift vouchers they bought. Only an address finds them.
    pub vouchers: Vec<GiftVoucher>,
}

#[derive(Default)]
pub struct Deleted {
    pub bookings: usize,
    pub conversations: usize,
    pub waiting: usize,
    pub wishes: usize,
    pub subscribers: usize,
    pub vouchers: usize,
    /// Bookings that still need their details, because the trip isn't over.
    pub kept: usize,
    /// Gift vouchers whose receipt nobody checked yet.
    pub kept_vouchers: usize,
}

/// Find a person by their email address, or by the reference of one booking.
pub async fn find(search: &str) -> laravel::Result<Found> {
    let search = search.trim();

    if search.is_empty() {
        return Ok(Found::default());
    }

    let (whose, written) = if let Some(email) = email_in(search) {
        (
            Booking::guests.exists_where(Condition::from(db::raw!("lower(guests.email) = {email}"))),
            Condition::from(db::raw!("lower(email) = {email}")),
        )
    } else {
        let reference = tidy(search);

        (
            Booking::reference.eq(&reference),
            // Anyone can type a reference, so the address has to fit too...
            Condition::from(db::raw!(
                "booking_reference = {reference} AND EXISTS (
                     SELECT 1 FROM guests JOIN bookings ON bookings.id = guests.booking_id
                     WHERE bookings.reference = {reference} AND lower(guests.email) = lower(conversations.email))"
            )),
        )
    };

    Ok(Found {
        bookings: Booking::query()
            .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
            .filter(whose)
            .order_by(Booking::id.asc())
            .get()
            .await?,
        conversations: Conversation::query()
            .filter(written)
            .order_by(Conversation::id.asc())
            .get()
            .await?,
        waiting: match email_in(search) {
            Some(email) => {
                WaitingListEntry::query()
                    .with(WaitingListEntry::departure.with(Departure::tour_package))
                    .filter(WaitingListEntry::email.eq(&email))
                    .order_by(WaitingListEntry::id.asc())
                    .get()
                    .await?
            }
            None => Vec::new(),
        },
        wishes: match email_in(search) {
            Some(email) => {
                DateWish::query()
                    .with(DateWish::tour_package)
                    .filter(DateWish::email.eq(&email))
                    .order_by(DateWish::id.asc())
                    .get()
                    .await?
            }
            None => Vec::new(),
        },
        subscribers: match email_in(search) {
            Some(email) => Subscriber::query().filter(Subscriber::email.eq(&email)).get().await?,
            None => Vec::new(),
        },
        vouchers: match email_in(search) {
            Some(email) => gift_vouchers::bought_by(&email).await?,
            None => Vec::new(),
        },
    })
}

/// The guests on a booking whose details belong to whoever was searched for. The lead guest gave everyone's details, so
/// theirs stand for the whole booking. Anyone else has only their own.
pub fn guests_of<'a>(booking: &'a Booking, search: &str) -> Vec<&'a Guest> {
    let email = email_in(search);
    let is_email = |guest: &Guest| guest.email.as_ref().map(|text| text.to_lowercase()) == email;
    let is_everyone = email.is_none() || booking.guests.iter().any(|guest| guest.is_lead && is_email(guest));

    booking
        .guests
        .iter()
        .filter(|guest| is_everyone || is_email(guest))
        .collect()
}

/// Whether nobody needs the details to run the trip any more. Needs the guests, the departure and its package.
pub fn is_over(booking: &Booking) -> laravel::Result<bool> {
    let departure = &booking.departure;

    Ok(matches!(booking.state(), SeatState::Cancelled | SeatState::Expired)
        || departure.status == DepartureStatus::Completed
        || departure.last_day() < philippine_time::today()?)
}

/// Remove a person from everything the company keeps, except the money and dates of their bookings.
pub async fn delete(actor: &User, search: &str) -> laravel::Result<Deleted> {
    let found = find(search).await?;
    let mut deleted = Deleted::default();

    for booking in &found.bookings {
        if booking.guest_details_deleted_at.is_some() {
            // A review stays when the details go by themselves, because the guest wrote it for everyone...
            deleted.bookings += usize::from(reviews::withdraw(Some(actor), booking.id).await?);
            continue;
        }

        if is_over(booking)? {
            let guests: Vec<u64> = guests_of(booking, search).iter().map(|guest| guest.id).collect();
            forget(Some(actor), booking.id, &guests).await?;

            if guests.len() == booking.guests.len() {
                reviews::withdraw(Some(actor), booking.id).await?;
            }

            deleted.bookings += 1;
        } else {
            deleted.kept += 1;
        }
    }

    for conversation in &found.conversations {
        conversations::delete(Some(actor), conversation.id).await?;
        deleted.conversations += 1;
    }

    for entry in &found.waiting {
        waiting_list::remove(actor, entry.id).await?;
        deleted.waiting += 1;
    }

    for wish in &found.wishes {
        date_wishes::remove(actor, wish.id).await?;
        deleted.wishes += 1;
    }

    for subscriber in &found.subscribers {
        news::stop(Some(actor), subscriber.id).await?;
        deleted.subscribers += 1;
    }

    for voucher in &found.vouchers {
        if voucher.status == GiftVoucherStatus::Waiting {
            deleted.kept_vouchers += 1;
        } else {
            gift_vouchers::forget(Some(actor), voucher.id).await?;
            deleted.vouchers += 1;
        }
    }

    Ok(deleted)
}

/// Remove the details of guests whose trip was before this day, what its guides reported, conversations that ended before
/// it, and who bought a gift voucher that was used up by then.
pub async fn delete_before(day: Date) -> laravel::Result<()> {
    let bookings = Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .filter(
            Booking::guest_details_deleted_at.is_null()
                & Booking::departure.exists_where(Departure::departs_on.lt(day)),
        )
        .order_by(Booking::id.asc())
        .get()
        .await?;

    for booking in &bookings {
        if is_over(booking)? {
            let guests: Vec<u64> = booking.guests.iter().map(|guest| guest.id).collect();
            forget(None, booking.id, &guests).await?;
        }
    }

    trip_reports::delete_before(day).await?;

    let start = philippine_time::moment(day, "00:00")?;
    let conversations = Conversation::query()
        .filter(Conversation::last_message_at.lt(start))
        .order_by(Conversation::id.asc())
        .get()
        .await?;

    for conversation in &conversations {
        conversations::delete(None, conversation.id).await?;
    }

    for voucher in gift_vouchers::done_before(day).await? {
        gift_vouchers::forget(None, voucher.id).await?;
    }

    Ok(())
}

async fn forget(actor: Option<&User>, id: u64, guest_ids: &[u64]) -> laravel::Result<()> {
    db::transaction(async |tx| {
        let (_, mut booking) = lock(id).await?;
        let is_everyone = booking.guests.iter().all(|guest| guest_ids.contains(&guest.id));

        for mut guest in booking.guests.iter().cloned() {
            if !guest_ids.contains(&guest.id) {
                continue;
            }

            let reasons = (
                guest.cancellation_reason.is_some(),
                guest.no_show_override_reason.is_some(),
            );
            // The nationality stays, because on its own it names nobody and reports count it...
            update!(guest {
                first_name: None::<String>,
                last_name: None::<String>,
                birthday: None::<BirthDate>,
                address: None::<String>,
                email: None::<String>,
                contact_number: None::<String>,
                whatsapp_number: None::<String>,
                cancellation_reason: reasons.0.then_some(DELETED),
                no_show_override_reason: reasons.1.then_some(DELETED),
            })
            .await?;
            update!(Waiver::query().filter(Waiver::guest_id.eq(guest.id)) { signed_by: None::<String> }).await?;
        }

        if is_everyone {
            let reason = booking.over_capacity_reason.is_some().then_some(DELETED);
            let no_invoice = booking.no_invoice_reason.is_some().then_some(DELETED);
            let exception = booking.balance_exception_reason.is_some().then_some(DELETED);
            update!(booking {
                emergency_contact_name: None::<String>,
                emergency_contact_number: None::<String>,
                guest_request: None::<String>,
                pickup_address: None::<String>,
                dropoff_address: None::<String>,
                flight_number: None::<String>,
                office_note: None::<String>,
                invoice_name: None::<String>,
                invoice_address: None::<String>,
                invoice_tax_number: None::<String>,
                no_invoice_reason: no_invoice,
                over_capacity_reason: reason,
                balance_exception_reason: exception,
                guest_details_deleted_at: laravel::now(),
            })
            .await?;
            payments::forget(id).await?;
            GuestEmail::query()
                .filter(GuestEmail::booking_id.eq(id))
                .delete()
                .await?;
            update!(CancellationRequest::query().filter(CancellationRequest::booking_id.eq(id) & CancellationRequest::dismissal_reason.is_not_null()) {
                dismissal_reason: DELETED,
            })
            .await?;
            update!(DiscountRequest::query().filter(DiscountRequest::booking_id.eq(id) & DiscountRequest::refusal_reason.is_not_null()) {
                refusal_reason: DELETED,
            })
            .await?;
            update!(MoveRequest::query().filter(MoveRequest::booking_id.eq(id) & MoveRequest::refusal_reason.is_not_null()) {
                refusal_reason: DELETED,
            })
            .await?;
            update!(CancellationRequest::query().filter(CancellationRequest::booking_id.eq(id)) { reason: DELETED })
                .await?;
            update!(DiscountRequest::query().filter(DiscountRequest::booking_id.eq(id)) { reason: DELETED }).await?;
            update!(MoveRequest::query().filter(MoveRequest::booking_id.eq(id)) { note: None::<String> }).await?;
        }

        tx.query("SELECT forget_guests_in_history($1)")
            .bind(i64::try_from(id)?)
            .statement()
            .await?;

        audit::changed(
            actor,
            AuditAction::GuestDetailsDeleted,
            &booking,
            None,
            json!({ "guests": guest_ids.len() }),
        )
        .await
    })
    .await
}

/// Everything the company keeps about a person, for a guest who asks for a copy. Private notes stay in the office.
pub async fn sheet(actor: &User, search: &str) -> laravel::Result<String> {
    let found = find(search).await?;
    let mut rows = csv::row(["About", "Detail", "Value"]);
    let mut add = |about: &str, detail: &str, value: Option<&str>| {
        if let Some(value) = value {
            rows.push_str(&csv::row([about, detail, value]));
        }
    };

    for booking in &found.bookings {
        let about = format!("Booking {}", booking.reference);
        audit::changed(Some(actor), AuditAction::GuestDetailsExported, booking, None, json!({})).await?;
        let guests = guests_of(booking, search);
        let is_everyone = guests.len() == booking.guests.len();
        add(&about, "Trip", Some(&booking.departure.tour_package.title));
        add(&about, "Date", Some(&booking.departure.departs_on.to_string()));
        add(
            &about,
            "Booked on",
            Some(&philippine_time::day_of(booking.created_at)?.to_string()),
        );

        for guest in guests {
            let about = format!("{about}, {}", guest_label(guest));
            let birthday = guest.birthday.as_deref().map(|day| day.0.to_string());
            let price = format!("PHP {}.{:02}", guest.price_centavos / 100, guest.price_centavos % 100);
            add(&about, "Name", guest.name().as_deref());
            add(&about, "Birthday", birthday.as_deref());
            add(&about, "Nationality", guest.nationality.as_deref());
            add(&about, "Address", guest.address.as_deref().map(String::as_str));
            add(&about, "Email", guest.email.as_deref());
            add(&about, "Contact number", guest.contact_number.as_deref());
            add(&about, "WhatsApp number", guest.whatsapp_number.as_deref());
            add(&about, "Price", Some(&price));

            for extra in guest.extras.iter() {
                let price = extra.price_centavos;
                let text = format!("{}, PHP {}.{:02}", extra.name, price / 100, price % 100);
                add(&about, "Extra", Some(&text));
            }

            add(&about, "Cancelled because", guest.cancellation_reason.as_deref());

            if let Some(waiver) = Waiver::query().filter(Waiver::guest_id.eq(guest.id)).first().await? {
                let signed_on = philippine_time::day_of(waiver.signed_at)?.to_string();
                add(&about, "Waiver signed by", waiver.signed_by.as_deref());
                add(&about, "Waiver signed on", Some(&signed_on));
                add(&about, "Waiver", Some(&waiver.body));
            }
        }

        if !is_everyone {
            continue;
        }

        let contact = [&booking.emergency_contact_name, &booking.emergency_contact_number];
        add(&about, "Emergency contact", contact[0].as_deref().map(String::as_str));
        add(&about, "Emergency number", contact[1].as_deref().map(String::as_str));
        add(&about, "Request", booking.guest_request.as_deref().map(String::as_str));
        add(&about, "Pick-up", booking.pickup_address.as_deref().map(String::as_str));
        add(
            &about,
            "Drop-off",
            booking.dropoff_address.as_deref().map(String::as_str),
        );
        add(
            &about,
            "Invoice for",
            booking.invoice_name.as_deref().map(String::as_str),
        );
        add(
            &about,
            "Address on the invoice",
            booking.invoice_address.as_deref().map(String::as_str),
        );
        add(
            &about,
            "TIN on the invoice",
            booking.invoice_tax_number.as_deref().map(String::as_str),
        );
        add(&about, "Flight", booking.flight_number.as_deref().map(String::as_str));

        if let Some(review) = reviews::of_booking(booking.id).await? {
            add(&about, "Review by", Some(&review.author));
            add(&about, "Rating", Some(&format!("{} of 5", review.rating)));
            add(&about, "Review", review.body.as_deref());
        }

        for payment in Payment::query()
            .filter(Payment::booking_id.eq(booking.id))
            .order_by(Payment::id.asc())
            .get()
            .await?
        {
            let what = match (payment.kind, payment.status) {
                (PaymentKind::Refund, _) => "Refund",
                (_, PaymentStatus::Accepted) => "Payment",
                (_, PaymentStatus::Waiting) => "Payment to check",
                (_, PaymentStatus::Refused) => "Refused payment",
            };
            let amount = payment.amount_centavos;
            let mut text = format!("PHP {}.{:02}", amount / 100, amount % 100);
            text.push_str(&format!(" by {} on {}", payment.way, payment.paid_on));

            if let Some(number) = &payment.reference {
                text.push_str(&format!(", number {number}"));
            }

            add(&about, what, Some(&text));
        }

        for email in GuestEmail::query()
            .filter(GuestEmail::booking_id.eq(booking.id))
            .order_by(GuestEmail::id.asc())
            .get()
            .await?
        {
            let text = format!("{}\n\n{}", email.subject, email.message);
            add(&about, &format!("Email to {}", email.recipient), Some(&text));
        }
    }

    for conversation in &found.conversations {
        let about = format!("Conversation {}", conversation.reference);
        add(&about, "Name", Some(&conversation.name));
        add(&about, "Email", Some(&conversation.email));
        add(&about, "Subject", Some(&conversation.subject));

        for message in ConversationMessage::query()
            .filter(
                ConversationMessage::conversation_id.eq(conversation.id)
                    & ConversationMessage::kind.is_in([MessageKind::Customer, MessageKind::Answer]),
            )
            .order_by(ConversationMessage::id.asc())
            .get()
            .await?
        {
            let detail = match message.kind {
                MessageKind::Customer => "They wrote",
                _ => "We answered",
            };
            add(&about, detail, Some(&message.body));
        }

        audit::changed(
            Some(actor),
            AuditAction::GuestDetailsExported,
            conversation,
            None,
            json!({}),
        )
        .await?;
    }

    for entry in &found.waiting {
        let departure = &entry.departure;
        audit::changed(
            Some(actor),
            AuditAction::GuestDetailsExported,
            &**departure,
            None,
            json!({}),
        )
        .await?;
        add("Waiting list", "Trip", Some(&departure.tour_package.title));
        add("Waiting list", "Date", Some(&departure.departs_on.to_string()));
        add("Waiting list", "Email", Some(&entry.email));
        add("Waiting list", "Guests", Some(&entry.guests.to_string()));
    }

    for voucher in &found.vouchers {
        let about = format!("Gift voucher {}", voucher.reference);
        let amount = format!(
            "PHP {}.{:02}",
            voucher.amount_centavos / 100,
            voucher.amount_centavos % 100
        );
        audit::changed(Some(actor), AuditAction::GuestDetailsExported, voucher, None, json!({})).await?;
        add(&about, "Worth", Some(&amount));
        add(&about, "Name", voucher.buyer_name.as_deref());
        add(&about, "Email", voucher.buyer_email.as_deref());
        add(&about, "For", voucher.for_name.as_deref());
        add(&about, "Message", voucher.message.as_deref());
        add(&about, "Paid by", voucher.way.as_deref());
        add(&about, "Receipt number", voucher.payment_number.as_deref());
    }

    for wish in &found.wishes {
        audit::changed(
            Some(actor),
            AuditAction::GuestDetailsExported,
            &*wish.tour_package,
            None,
            json!({}),
        )
        .await?;
        add("Wants to hear about a date", "Trip", Some(&wish.tour_package.title));
        add("Wants to hear about a date", "Email", Some(&wish.email));
    }

    for subscriber in &found.subscribers {
        audit::changed(
            Some(actor),
            AuditAction::GuestDetailsExported,
            &tenancy::company().await?,
            None,
            json!({}),
        )
        .await?;
        add("News by email", "Email", Some(&subscriber.email));
        add(
            "News by email",
            "Asked on",
            Some(&philippine_time::day_of(subscriber.asked_at)?.to_string()),
        );

        if let Some(confirmed_at) = subscriber.confirmed_at {
            add(
                "News by email",
                "Said yes on",
                Some(&philippine_time::day_of(confirmed_at)?.to_string()),
            );
        }
    }

    Ok(rows)
}

fn email_in(search: &str) -> Option<String> {
    search.contains('@').then(|| search.trim().to_lowercase())
}
