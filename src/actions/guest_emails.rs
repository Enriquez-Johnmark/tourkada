use laravel::mail::Address;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::bookings::guest_label;
use crate::actions::payments::Money;
use crate::actions::{atomically, audit, date_changes, reviews};
use crate::jobs::SendGuestEmail;
use crate::mail::{GuestMail, long_day, pesos};
use crate::models::{
    AuditAction, Booking, Departure, DepartureStatus, Guest, GuestEmail, GuestEmailKind, GuestEmailStatus, SeatState,
    TourPackage, User,
};
use crate::{philippine_time, tenancy};

/// Guests are reminded once, this many days before their trip.
pub const REMINDER_DAYS: i64 = 3;

/// When guests are back on the last day of a trip without a return time.
const BACK_AT: &str = "16:00";
/// The last hour in which the schedule writes to guests, so a trip that ends later is written to before it ends.
const LATEST_BACK_AT: &str = "18:00";

/// Why a booking gets no email.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unreachable {
    NotConfirmed,
    NoAddress,
}

pub struct NewEmail {
    pub kind: GuestEmailKind,
    pub subject: String,
    pub message: String,
    /// Set when it must never be sent twice.
    pub once_key: Option<String>,
}

/// Who gets the emails about a booking: its lead guest, or else the agent who brought it. Needs the guests and the
/// agent.
pub fn recipient(booking: &Booking) -> Option<&str> {
    let lead = booking
        .guests
        .iter()
        .find(|guest| guest.is_lead)
        .and_then(|guest| guest.email.as_deref());

    lead.or_else(|| booking.agent.as_ref().map(|agent| agent.email.as_str()))
}

/// Why a booking can't get its confirmation, if it can't. Needs the guests and the agent.
pub fn problem(booking: &Booking) -> Option<Unreachable> {
    if booking.state() != SeatState::Confirmed {
        Some(Unreachable::NotConfirmed)
    } else if recipient(booking).is_none() {
        Some(Unreachable::NoAddress)
    } else {
        None
    }
}

/// Write an email and queue it. Answers whether there was anyone to send it to. Needs the guests and the agent.
pub async fn queue(actor: Option<&User>, booking: &Booking, new: NewEmail) -> laravel::Result<bool> {
    let Some(recipient) = recipient(booking) else {
        return Ok(false);
    };
    let email = create!(GuestEmail {
        booking_id: booking.id,
        kind: new.kind,
        subject: new.subject,
        message: new.message,
        recipient: recipient,
        once_key: new.once_key,
        created_by: actor.map(|actor| actor.id),
    })
    .await?;

    audit::changed(
        actor,
        AuditAction::GuestEmailed,
        booking,
        None,
        json!({ "email": email.subject }),
    )
    .await?;
    dispatch(&email).await?;

    Ok(true)
}

/// Whether an email with this key was written already.
pub async fn was_queued(once_key: &str) -> laravel::Result<bool> {
    GuestEmail::query()
        .filter(GuestEmail::once_key.eq(once_key))
        .exists()
        .await
}

/// The bookings of a departure that still have a guest, with what an email needs.
pub async fn bookings_on(departure_id: u64) -> laravel::Result<Vec<Booking>> {
    Booking::query()
        .with((Booking::guests, Booking::agent))
        .filter(Booking::departure_id.eq(departure_id) & Booking::with_guests_left())
        .order_by(Booking::id.asc())
        .get()
        .await
}

/// Send the confirmation of these bookings to those who can get it. Answers how many that were. `again` allows a
/// second one to someone who already has theirs.
pub async fn confirm(actor: &User, bookings: &[Booking], again: bool) -> laravel::Result<usize> {
    atomically(async || {
        let ids = bookings.iter().map(|booking| booking.id);
        let already: Vec<u64> = GuestEmail::query()
            .filter(
                GuestEmail::booking_id.is_in(ids)
                    & GuestEmail::kind.eq(GuestEmailKind::Confirmation)
                    & GuestEmail::status.is_in([GuestEmailStatus::Queued, GuestEmailStatus::Sent]),
            )
            .get()
            .await?
            .iter()
            .map(|email| email.booking_id)
            .collect();
        let mut count = 0;

        for booking in bookings {
            if problem(booking).is_some() || (!again && already.contains(&booking.id)) {
                continue;
            }

            let email = NewEmail {
                kind: GuestEmailKind::Confirmation,
                subject: format!("Your booking {} is confirmed", booking.reference),
                message: "Your booking is confirmed. Here are the details of your trip.\n\n\
                    Reply to this email if something isn't right."
                    .to_owned(),
                once_key: None,
            };
            count += usize::from(queue(Some(actor), booking, email).await?);
        }

        Ok(count)
    })
    .await
}

/// Send what a Manager wrote to each of these bookings, in an email of its own, so guests never see each other's
/// addresses. Answers how many were reached.
pub async fn message(actor: &User, bookings: &[Booking], subject: &str, text: &str) -> laravel::Result<usize> {
    atomically(async || {
        let mut count = 0;

        for booking in bookings {
            let email = NewEmail {
                kind: GuestEmailKind::Message,
                subject: subject.to_owned(),
                message: text.to_owned(),
                once_key: None,
            };
            count += usize::from(queue(Some(actor), booking, email).await?);
        }

        Ok(count)
    })
    .await
}

/// Tell everyone who has a seat on a coming departure of this package what changed about their trip.
pub async fn itinerary_changed(actor: &User, package_id: u64, what: &str) -> laravel::Result<()> {
    for booking in affected_by(package_id).await? {
        let email = NewEmail {
            kind: GuestEmailKind::ItineraryChange,
            subject: format!("A change to your trip {}", booking.reference),
            message: format!("Something about your trip has changed.\n\n{what}"),
            once_key: None,
        };
        queue(Some(actor), &booking, email).await?;
    }

    Ok(())
}

/// Bookings with a seat on a departure of this package that is still to come.
pub async fn affected_by(package_id: u64) -> laravel::Result<Vec<Booking>> {
    Booking::query()
        .with((Booking::guests, Booking::agent))
        .filter(
            Booking::departure.exists_where(
                Departure::tour_package_id.eq(package_id)
                    & Departure::departs_on.ge(philippine_time::today()?)
                    & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]),
            ) & (Booking::in_state(SeatState::Confirmed) | Booking::in_state(SeatState::Held)),
        )
        .order_by(Booking::id.asc())
        .get()
        .await
}

/// Remind the confirmed guests of the current company whose trip is near and hasn't left.
pub async fn remind() -> laravel::Result<()> {
    let today = philippine_time::today()?;
    let departures = Departure::query()
        .with((
            Departure::tour_package,
            Departure::bookings.with((Booking::guests, Booking::agent)),
        ))
        .filter(
            Departure::departs_on.between(today, today + REMINDER_DAYS.days())
                & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]),
        )
        .get()
        .await?;

    for departure in &departures {
        let confirmed: usize = departure
            .bookings
            .iter()
            .flat_map(|booking| booking.guests.iter())
            .filter(|guest| guest.confirmed_at.is_some() && guest.cancelled_at.is_none())
            .count();
        // Below its minimum it may still be cancelled, so a reminder would promise too much...
        let will_run =
            departure.status == DepartureStatus::Confirmed || confirmed >= usize::try_from(departure.min_pax)?;

        if !departure.takes_bookings()? || !will_run {
            continue;
        }

        for booking in departure.bookings.iter().filter(|booking| problem(booking).is_none()) {
            let once_key = format!("reminder:{}:{}", booking.id, departure.key_for_emails());

            if was_queued(&once_key).await? {
                continue;
            }

            let email = NewEmail {
                kind: GuestEmailKind::Reminder,
                subject: format!("Your trip is on {}", long_day(departure.departs_on)),
                message: "Your trip is near. Here is what you need to know.".to_owned(),
                once_key: Some(once_key),
            };
            queue(None, booking, email).await?;
        }
    }

    Ok(())
}

/// Tell a booking who was cancelled and what it costs. Call it once, after the seats are free.
pub async fn cancelled(actor: Option<&User>, booking_id: u64, guest_ids: &[u64]) -> laravel::Result<()> {
    let booking = Booking::query()
        .with((
            Booking::guests,
            Booking::agent,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(Booking::id.eq(booking_id))
        .first_or_fail()
        .await?;
    let leaving: Vec<&Guest> = booking
        .guests
        .iter()
        .filter(|guest| guest_ids.contains(&guest.id))
        .collect();
    let names: Vec<String> = leaving.iter().map(|guest| guest_label(guest)).collect();
    let fee: i64 = leaving.iter().filter_map(|guest| guest.cancellation_fee_centavos).sum();
    let is_everyone = booking.state() == SeatState::Cancelled;
    let left = Money::of(&booking)?.left_centavos;
    let mut message = format!("Cancelled: {}.", names.join(", "));
    message += &match fee {
        0 => "\n\nThere is no cancellation fee.".to_owned(),
        fee => format!("\n\nCancellation fee: {}.", pesos(fee)),
    };

    if left < 0 {
        message += &format!(
            "\n\nYou paid {} more than you owe now. We'll contact you about it.",
            pesos(-left)
        );
    } else if is_everyone && left > 0 {
        message += &format!("\n\n{} is left to pay. We'll contact you about it.", pesos(left));
    }

    let email = NewEmail {
        kind: GuestEmailKind::Cancelled,
        subject: if is_everyone {
            format!("Your booking {} is cancelled", booking.reference)
        } else {
            format!("Your booking {} has fewer guests now", booking.reference)
        },
        message,
        once_key: None,
    };
    queue(actor, &booking, email).await?;

    Ok(())
}

/// Write to the guests of the current company whose trip ends today, once they are back. Only packages with a message
/// of their own do this.
pub async fn after_trips() -> laravel::Result<()> {
    let today = philippine_time::today()?;
    let now = laravel::now().timestamp();
    let bookings = Booking::query()
        .with((
            Booking::guests,
            Booking::agent,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(Booking::departure.exists_where(
            Departure::departs_on.between(today - reviews::LONGEST_TRIP_DAYS.days(), today)
                & Departure::status.is_in([
                    DepartureStatus::Scheduled,
                    DepartureStatus::Confirmed,
                    DepartureStatus::Completed,
                ])
                & Departure::tour_package.exists_where(TourPackage::after_trip_message.is_not_null()),
        ))
        .order_by(Booking::id.asc())
        .get()
        .await?;

    for booking in &bookings {
        let departure = &booking.departure;
        let package = &departure.tour_package;
        let Some(message) = package.after_trip_message.clone() else {
            continue;
        };
        let back_at = package.arrival_time.as_deref().unwrap_or(BACK_AT).min(LATEST_BACK_AT);
        let once_key = format!("after-trip:{}", booking.id);

        if departure.last_day() != today
            || departure.moment(today, back_at)? > now
            || !was_there(booking)
            || was_queued(&once_key).await?
        {
            continue;
        }

        let email = NewEmail {
            kind: GuestEmailKind::AfterTrip,
            subject: format!("Thank you for joining {}", package.title),
            message,
            once_key: Some(once_key),
        };
        queue(None, booking, email).await?;
    }

    Ok(())
}

/// Whether someone on the booking was on the trip, as far as anyone marked. Needs the guests.
fn was_there(booking: &Booking) -> bool {
    booking
        .guests
        .iter()
        .any(|guest| guest.confirmed_at.is_some() && guest.cancelled_at.is_none() && guest.no_show_at.is_none())
}

/// Try a failed email again, to the address the booking has now.
pub async fn retry(id: u64) -> laravel::Result<()> {
    atomically(async || {
        let mut email = GuestEmail::query()
            .with(GuestEmail::booking.with((Booking::guests, Booking::agent)))
            .filter(GuestEmail::id.eq(id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;

        if email.status != GuestEmailStatus::Failed {
            invalid!(status => "This email didn't fail, so it isn't sent again.");
        }

        let Some(recipient) = recipient(&email.booking).map(str::to_owned) else {
            invalid!(status => "This booking has no email address any more.");
        };
        update!(email {
            recipient: recipient,
            status: GuestEmailStatus::Queued,
        })
        .await?;

        dispatch(&email).await
    })
    .await
}

/// Build an email whose turn has come, or note that it is no longer true and answer nothing.
pub async fn prepare(id: u64) -> laravel::Result<Option<(Address, GuestMail)>> {
    let email = GuestEmail::query()
        .with(GuestEmail::booking.with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        )))
        .filter(GuestEmail::id.eq(id) & GuestEmail::status.eq(GuestEmailStatus::Queued))
        .first()
        .await?;
    let Some(email) = email else {
        return Ok(None);
    };

    let question = match email.kind {
        GuestEmailKind::DateChange | GuestEmailKind::DepartureCancelled => {
            date_changes::waiting_for(email.booking_id).await?
        }
        _ => None,
    };

    if !still_true(&email, question.is_some()).await? {
        mark(id, GuestEmailStatus::Skipped).await?;

        return Ok(None);
    }

    let lead = email.booking.guests.iter().find(|guest| guest.is_lead);
    let recipient = Address::new(&email.recipient);
    let recipient = match lead {
        Some(lead) if lead.email.as_ref() == Some(&email.recipient) => {
            recipient.with_name(Guest::name(lead).unwrap_or_default())
        }
        _ => recipient,
    };

    Ok(Some((recipient, GuestMail::about(&email, question.as_ref()).await?)))
}

pub async fn mark(id: u64, status: GuestEmailStatus) -> laravel::Result<()> {
    let Some(mut email) = GuestEmail::find(id).await? else {
        return Ok(());
    };
    let sent_at = (status == GuestEmailStatus::Sent).then(laravel::now);

    update!(email {
        status: status,
        sent_at: sent_at
    })
    .await
}

async fn still_true(email: &GuestEmail, has_question: bool) -> laravel::Result<bool> {
    let booking = &email.booking;
    let is_coming = booking.departure.takes_bookings()?;

    Ok(match email.kind {
        GuestEmailKind::Confirmation | GuestEmailKind::Reminder => is_coming && booking.state() == SeatState::Confirmed,
        GuestEmailKind::Received
        | GuestEmailKind::ItineraryChange
        | GuestEmailKind::DateKept
        | GuestEmailKind::Moved => is_coming && booking.state() != SeatState::Cancelled,
        GuestEmailKind::DateChange | GuestEmailKind::DepartureCancelled => has_question,
        // It goes to nobody but the guest, even when the address was removed meanwhile...
        GuestEmailKind::ReviewRequest => {
            booking
                .guests
                .iter()
                .any(|guest| guest.is_lead && guest.email.as_ref() == Some(&email.recipient))
                && reviews::may_write(booking)?
                && reviews::of_booking(booking.id).await?.is_none()
        }
        GuestEmailKind::BalanceDue => {
            is_coming && booking.state() == SeatState::Confirmed && Money::of(booking)?.left_centavos > 0
        }
        // An invitation for tonight is of no use tomorrow...
        GuestEmailKind::AfterTrip => booking.departure.last_day() == philippine_time::today()? && was_there(booking),
        GuestEmailKind::Message
        | GuestEmailKind::Cancelled
        | GuestEmailKind::Refund
        | GuestEmailKind::PaymentAccepted
        | GuestEmailKind::PaymentRefused => true,
    })
}

async fn dispatch(email: &GuestEmail) -> laravel::Result<()> {
    SendGuestEmail {
        company_id: tenancy::company().await?.id,
        guest_email_id: email.id,
    }
    .dispatch()
    .await?;

    Ok(())
}
