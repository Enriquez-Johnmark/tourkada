use laravel::model::update;
use laravel::prelude::*;
use laravel::time::SignedDuration;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::bookings::{self, guest_label};
use crate::actions::{atomically, audit, payments};
use crate::mail::pesos;
use crate::models::{AuditAction, Booking, Departure, Guest, Mark, SeatState, User};

/// Mark a guest as arrived or no-show, or take the mark away. Doing it twice changes nothing the second time, because
/// two guides may mark the same guest at the same moment.
///
/// A mark made without a signal arrives later. `ago` says how much, and whatever someone decided since then stays.
pub async fn mark(actor: &User, guest_id: u64, mark: Option<Mark>, ago: SignedDuration) -> laravel::Result<()> {
    atomically(async || {
        let (departure, booking, mut guest) = lock(guest_id).await?;
        let now = laravel::now().timestamp();

        if departure.status.is_final() {
            invalid!(mark => format!("This departure is {}, so its marks can't change.", departure.status.word()));
        }

        if !departure.takes_check_ins()? {
            invalid!(mark => "Guests can be checked in from the day of the trip.");
        }

        if guest.state_at(now) != SeatState::Confirmed {
            invalid!(mark => "This guest has no confirmed seat. Ask a Manager.");
        }

        let made_at = now - ago;

        if guest.mark() == mark || guest.marked_at.is_some_and(|marked_at| marked_at > made_at) {
            return Ok(());
        }

        let before = guest.mark();

        if mark == Some(Mark::Arrived) {
            refuse_unpaid(&booking, &guest).await?;
        }

        update!(guest {
            arrived_at: (mark == Some(Mark::Arrived)).then_some(made_at),
            no_show_at: (mark == Some(Mark::NoShow)).then_some(made_at),
            marked_at: made_at,
            no_show_override_reason: None::<String>,
        })
        .await?;

        let action = match mark {
            Some(Mark::Arrived) => AuditAction::GuestArrived,
            Some(Mark::NoShow) => AuditAction::GuestNoShow,
            None => AuditAction::GuestMarkRemoved,
        };
        record(
            actor,
            action,
            &booking,
            &guest,
            json!({ "mark": before }),
            json!({ "mark": mark }),
        )
        .await
    })
    .await
}

/// Whoever owes money can't join, unless a Manager made an exception (BR-15a). A company that says nothing about paying
/// here keeps its money elsewhere, so nobody is refused.
async fn refuse_unpaid(booking: &Booking, guest: &Guest) -> laravel::Result<()> {
    if booking.balance_exception_reason.is_some() || !payments::takes().await? {
        return Ok(());
    }

    let mut booking = booking.clone();
    booking.load((Booking::payments, Booking::departure)).await?;
    // Someone who comes late pays the whole price, and not the fee of a no-show...
    let fee = if guest.no_show_at.is_some() {
        booking.price_of(guest) - booking.owed_by(guest, booking.departure.departs_on)?
    } else {
        0
    };
    let left = payments::left_at_check_in(&booking)? + fee;

    if left > 0 && guest.no_show_at.is_some() {
        invalid!(mark => format!(
            "{} is left to pay if this guest comes. Take the no-show away first, then write down the money.",
            pesos(left)
        ));
    }

    if left > 0 {
        invalid!(mark => format!(
            "{} is left to pay. Write down the money first, or ask a Manager.",
            pesos(left)
        ));
    }

    Ok(())
}

/// Decide that a no-show costs the guest nothing, even after the trip is completed.
pub async fn override_no_show(actor: &User, guest_id: u64, reason: &str) -> laravel::Result<()> {
    atomically(async || {
        let (_, booking, mut guest) = lock(guest_id).await?;

        if guest.no_show_at.is_none() || guest.cancelled_at.is_some() {
            invalid!(status => "Only a guest marked as a no-show can be overridden.");
        }

        let before = json!({ "reason": guest.no_show_override_reason });
        update!(guest {
            no_show_override_reason: reason
        })
        .await?;

        record(
            actor,
            AuditAction::NoShowOverridden,
            &booking,
            &guest,
            before,
            json!({ "reason": reason }),
        )
        .await
    })
    .await
}

async fn lock(guest_id: u64) -> laravel::Result<(Departure, Booking, Guest)> {
    let booking_id = Guest::find(guest_id).await?.or_abort(404)?.booking_id;
    let (departure, booking) = bookings::lock(booking_id).await?;
    let guest = booking
        .guests
        .iter()
        .find(|guest| guest.id == guest_id)
        .cloned()
        .or_abort(404)?;

    Ok((departure, booking, guest))
}

async fn record(
    actor: &User,
    action: AuditAction,
    booking: &Booking,
    guest: &Guest,
    mut before: Value,
    mut after: Value,
) -> laravel::Result<()> {
    before["guest"] = guest_label(guest).into();
    after["guest"] = guest_label(guest).into();

    audit::changed(Some(actor), action, booking, Some(before), after).await
}

/// How many confirmed guests of a departure nobody has marked yet.
pub async fn unmarked(departure: &Departure) -> laravel::Result<u64> {
    let now = laravel::now().timestamp();

    Guest::query()
        .has_where(Guest::booking, Booking::departure_id.eq(departure.id))
        .filter(Guest::in_state(SeatState::Confirmed, now) & Guest::arrived_at.is_null() & Guest::no_show_at.is_null())
        .count()
        .await
}
