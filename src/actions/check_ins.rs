use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::SignedDuration;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::audit;
use crate::actions::bookings::{self, guest_label};
use crate::models::{AuditAction, Booking, Departure, Guest, Mark, SeatState, User};

/// Mark a guest as arrived or no-show, or take the mark away. Doing it twice changes nothing the second time, because
/// two guides may mark the same guest at the same moment.
///
/// A mark made without a signal arrives later. `ago` says how much, and whatever someone decided since then stays.
pub async fn mark(actor: &User, guest_id: u64, mark: Option<Mark>, ago: SignedDuration) -> laravel::Result<()> {
    db::transaction(async |_| {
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

/// Decide that a no-show costs the guest nothing, even after the trip is completed.
pub async fn override_no_show(actor: &User, guest_id: u64, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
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
