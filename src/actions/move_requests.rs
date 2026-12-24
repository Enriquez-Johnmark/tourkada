use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit::{self, Auditable};
use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::{atomically, bookings, cancellation_requests, date_changes, office_alerts, seats};
use crate::mail::long_day;
use crate::models::{
    AuditAction, Booking, Departure, Guest, GuestEmailKind, MoveRequest, MoveRequestStatus, Rate, User,
};
use crate::philippine_time;

/// Dates a customer can ask for, with what the booking would cost there. Needs the guests.
pub async fn choices(booking: &Booking, from: &Departure) -> laravel::Result<Vec<(Departure, i64, i64)>> {
    let now = laravel::now().timestamp();
    let needed = date_changes::active_guests(booking).len();
    let mut choices = Vec::new();

    for (departure, left) in date_changes::other_dates(from, None, needed).await? {
        if !departure.is_private && departure.opens_on()?.is_none() && departure.booking_cutoff()? > now {
            let total = total_with(booking, &departure.rates());
            choices.push((departure, left, total));
        }
    }

    Ok(choices)
}

/// What the guests who are still coming would pay at these prices. Needs the guests.
pub fn total_with(booking: &Booking, rates: &[Rate]) -> i64 {
    booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .map(|guest| {
            let price = MoveRequest::price_of(rates, guest);

            price - booking.discount_on(price) + guest.extras_centavos()
        })
        .sum()
}

/// Ask the company to move a booking to another date of the same package.
pub async fn ask(booking_id: u64, departure_id: u64, note: Option<&str>) -> laravel::Result<()> {
    atomically(async || {
        let (from, booking) = bookings::lock(booking_id).await?;

        if !from.takes_bookings()? || date_changes::active_guests(&booking).is_empty() {
            invalid!(status => "This booking can't move to another date now. Contact us.");
        }

        if pending(booking.id).await?.is_some() {
            invalid!(status => "You already asked for another date. Withdraw that request first.");
        }

        if cancellation_requests::pending(booking.id).await?.is_some() {
            invalid!(status => "You asked to cancel. Withdraw that request first.");
        }

        let Some((to, _, total)) = choices(&booking, &from)
            .await?
            .into_iter()
            .find(|(departure, _, _)| departure.id == departure_id)
        else {
            invalid!(departure_id => "This date is no longer available. Choose another one.");
        };

        create!(MoveRequest {
            booking_id: booking.id,
            departure_id: to.id,
            rates: to.rates(),
            asked_on: philippine_time::today()?,
            note: note,
        })
        .await?;
        audit::changed(
            None,
            AuditAction::MoveRequested,
            &booking,
            None,
            json!({ "departure": to.audit_label(), "total_centavos": total, "note": note }),
        )
        .await?;
        office_alerts::send(
            &booking,
            &from,
            &format!("Booking {} asks for another date", booking.reference),
            &format!(
                "A customer wants to move to {}. Approve or refuse it on the booking's page.",
                long_day(to.departs_on)
            ),
        )
        .await
    })
    .await
}

pub async fn withdraw(booking_id: u64) -> laravel::Result<()> {
    atomically(async || {
        let (_, booking) = bookings::lock(booking_id).await?;
        let Some(request) = pending(booking.id).await? else {
            invalid!(status => "We already answered this request.");
        };
        decide(None, request, MoveRequestStatus::Withdrawn, None).await?;

        audit::changed(None, AuditAction::MoveWithdrawn, &booking, None, json!({})).await
    })
    .await
}

/// Move the booking, at the prices the customer saw. It keeps the terms and fees it was sold with.
pub async fn approve(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let request = MoveRequest::find(id).await?.or_abort(404)?;
        let old_id = Booking::find_or_fail(request.booking_id).await?.departure_id;
        let locked = date_changes::lock(&[Some(old_id), Some(request.departure_id)]).await?;
        let find_locked = |id: u64| locked.iter().find(|departure| departure.id == id);
        let from = find_locked(old_id).or_abort(404)?;
        let to = find_locked(request.departure_id).or_abort(404)?;
        let mut booking = bookings::lock_on(request.booking_id, from.id).await?;
        let request = still_pending(id).await?;
        let coming = date_changes::active_guests(&booking);

        if !from.takes_bookings()? {
            invalid!(status => "This booking's trip can't be changed now.");
        }

        if from.id == to.id || from.boat_id.is_some() || to.boat_id.is_some() || !to.takes_bookings()? {
            invalid!(status => "The new date takes no bookings any more. Refuse the request, and say which dates are left.");
        }

        if coming.is_empty() {
            invalid!(status => "The hold on these seats ran out. Hold them again first.");
        }

        if coming.iter().any(|guest| guest.confirmed_at.is_none()) && to.booking_cutoff()? <= laravel::now().timestamp()
        {
            invalid!(status => "Booking for the new date has closed, so seats can't be held there. Confirm this booking first.");
        }

        seats::reserve(to, coming.len(), None).await?;

        let old_total = booking.total();
        let new_total = total_with(&booking, &request.rates);

        for guest in booking.guests.iter().filter(|guest| guest.cancelled_at.is_none()) {
            let mut guest = Guest::clone(guest);
            let price = MoveRequest::price_of(&request.rates, &guest);
            update!(guest { price_centavos: price }).await?;
        }

        let days_left = request.asked_on.until(from.departs_on)?.get_days();
        let days_left = booking.days_left_when_moved.map_or(days_left, |days| days.min(days_left));
        let mut rates = request.rates.to_vec();
        // Prices that the package no longer has stay on the booking, because some of its guests pay them...
        rates.extend(
            booking
                .rates
                .iter()
                .filter(|old| request.rates.iter().all(|rate| rate.name != old.name))
                .cloned(),
        );
        update!(booking {
            departure_id: to.id,
            rates: rates,
            days_left_when_moved: days_left,
        })
        .await?;
        date_changes::hold_usual_time(&booking, to).await?;
        decide(Some(actor), request, MoveRequestStatus::Approved, None).await?;
        audit::changed(
            Some(actor),
            AuditAction::BookingMoved,
            &booking,
            Some(json!({ "departure": from.audit_label(), "total_centavos": old_total })),
            json!({ "departure": to.audit_label(), "total_centavos": new_total }),
        )
        .await?;

        let email = NewEmail {
            kind: GuestEmailKind::Moved,
            subject: format!("Your trip is now on {}", long_day(to.departs_on)),
            message: "As you asked, your booking has moved. Here are the new details.".to_owned(),
            once_key: None,
        };
        guest_emails::queue(Some(actor), &booking, email).await?;

        Ok(())
    })
    .await
}

pub async fn refuse(actor: &User, id: u64, reason: &str) -> laravel::Result<()> {
    atomically(async || {
        let booking_id = MoveRequest::find(id).await?.or_abort(404)?.booking_id;
        let (departure, booking) = bookings::lock(booking_id).await?;
        let request = still_pending(id).await?;
        decide(Some(actor), request, MoveRequestStatus::Refused, Some(reason)).await?;
        audit::changed(
            Some(actor),
            AuditAction::MoveRefused,
            &booking,
            None,
            json!({ "reason": reason }),
        )
        .await?;

        let email = NewEmail {
            kind: GuestEmailKind::Message,
            subject: format!("Your trip stays on {}", long_day(departure.departs_on)),
            message: format!(
                "We can't move your booking to the date you asked for.\n\nReason: {reason}\n\nYour booking stays as \
                 it was. You can ask for another date on the booking's page."
            ),
            once_key: None,
        };
        guest_emails::queue(Some(actor), &booking, email).await?;

        Ok(())
    })
    .await
}

/// The booking moved or ended in another way, so nobody has to answer any more.
pub async fn drop_pending(booking_id: u64) -> laravel::Result<()> {
    match pending(booking_id).await? {
        Some(request) => decide(None, request, MoveRequestStatus::Withdrawn, None).await,
        None => Ok(()),
    }
}

pub async fn pending(booking_id: u64) -> laravel::Result<Option<MoveRequest>> {
    MoveRequest::query()
        .filter(MoveRequest::booking_id.eq(booking_id) & MoveRequest::status.eq(MoveRequestStatus::Pending))
        .first()
        .await
}

async fn still_pending(id: u64) -> laravel::Result<MoveRequest> {
    let request = MoveRequest::find(id).await?.or_abort(404)?;

    if request.status != MoveRequestStatus::Pending {
        invalid!(status => "This request already has an answer.");
    }

    Ok(request)
}

async fn decide(
    actor: Option<&User>,
    mut request: MoveRequest,
    status: MoveRequestStatus,
    refusal_reason: Option<&str>,
) -> laravel::Result<()> {
    update!(request {
        status: status,
        refusal_reason: refusal_reason,
        decided_by: actor.map(|actor| actor.id),
        decided_at: laravel::now(),
    })
    .await
}
