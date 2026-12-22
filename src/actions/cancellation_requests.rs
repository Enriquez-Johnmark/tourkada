use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::bookings::guest_label;
use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::{audit, bookings, move_requests, office_alerts};
use crate::mail::pesos;
use crate::models::{
    AuditAction, Booking, CancellationRequest, CancellationRequestStatus, GuestEmailKind, SeatState, User,
};
use crate::philippine_time;

/// Ask the company to cancel these guests, or everyone. Seats and prices stay the same until it decides. The customer
/// asks without an account.
pub async fn ask(actor: Option<&User>, booking_id: u64, guest_ids: &[u64], reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (departure, booking) = bookings::lock(booking_id).await?;

        if !departure.is_upcoming()? {
            invalid!(status => "This trip can't be cancelled any more.");
        }

        if pending(booking.id).await?.is_some() {
            invalid!(status => "You already asked to cancel. Wait until the company answers, or withdraw your request.");
        }

        let staying: Vec<_> = booking
            .guests
            .iter()
            .filter(|guest| guest.cancelled_at.is_none())
            .collect();
        let leaving: Vec<_> = staying
            .iter()
            .filter(|guest| guest_ids.contains(&guest.id))
            .collect();

        if leaving.is_empty() || leaving.len() < guest_ids.len() {
            invalid!(guest_ids => "Choose guests who are still coming.");
        }

        let is_everyone = leaving.len() == staying.len();
        create!(CancellationRequest {
            booking_id: booking.id,
            guest_ids: (!is_everyone).then(|| guest_ids.to_vec()),
            requested_by: actor.map(|actor| actor.id),
            asked_on: philippine_time::today()?,
            reason: reason,
        })
        .await?;

        // Whoever cancels no longer waits for another date...
        move_requests::drop_pending(booking.id).await?;

        let names: Vec<String> = leaving.iter().map(|guest| guest_label(guest)).collect();
        audit::changed(
            actor,
            AuditAction::CancellationRequested,
            &booking,
            None,
            json!({ "guests": names, "cancellation_reason": reason }),
        )
        .await?;

        if actor.is_none() {
            office_alerts::send(
                &booking,
                &departure,
                &format!("Booking {} asks to cancel", booking.reference),
                "A customer wants to cancel. Answer them on the booking's page. The fee counts from today.",
            )
            .await?;
        }

        Ok(())
    })
    .await
}

/// Take back a request that nobody answered yet.
pub async fn withdraw(actor: Option<&User>, booking_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (_, booking) = bookings::lock(booking_id).await?;
        let Some(request) = pending(booking.id).await? else {
            invalid!(status => "The company already answered this request.");
        };
        decide(actor, request, CancellationRequestStatus::Withdrawn, None).await?;

        audit::changed(actor, AuditAction::CancellationWithdrawn, &booking, None, json!({})).await
    })
    .await
}

/// Cancel the guests as asked. The fee counts from the day of the request.
pub async fn accept(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (booking, request) = lock_pending(id).await?;
        let leaving: Vec<u64> = request.leaving(&booking.guests).iter().map(|guest| guest.id).collect();

        // Boxed, because one large transaction inside another can overflow the stack...
        Box::pin(bookings::cancel(
            Some(actor),
            booking.id,
            Some(&leaving),
            request.asked_on,
            &request.reason,
        ))
        .await?;

        if request.requested_by.is_none() {
            Box::pin(tell_customer_it_is_done(actor, booking.id, &leaving)).await?;
        }

        Ok(())
    })
    .await
}

/// Only for a duplicate or a mistake, because guests may always cancel.
pub async fn dismiss(actor: &User, id: u64, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (booking, request) = lock_pending(id).await?;
        let is_from_customer = request.requested_by.is_none();
        decide(Some(actor), request, CancellationRequestStatus::Dismissed, Some(reason)).await?;

        audit::changed(
            Some(actor),
            AuditAction::CancellationDismissed,
            &booking,
            None,
            json!({ "reason": reason }),
        )
        .await?;

        if is_from_customer {
            let message = format!("We didn't cancel anything on your booking.\n\nReason: {reason}");
            tell_customer(actor, &booking, "About your request to cancel", message).await?;
        }

        Ok(())
    })
    .await
}

async fn tell_customer_it_is_done(actor: &User, booking_id: u64, guest_ids: &[u64]) -> laravel::Result<()> {
    let booking = Booking::query()
        .with((Booking::guests, Booking::agent))
        .filter(Booking::id.eq(booking_id))
        .first_or_fail()
        .await?;
    let cancelled: Vec<_> = booking
        .guests
        .iter()
        .filter(|guest| guest_ids.contains(&guest.id))
        .collect();
    let names: Vec<String> = cancelled.iter().map(|guest| guest_label(guest)).collect();
    let fee: i64 = cancelled
        .iter()
        .filter_map(|guest| guest.cancellation_fee_centavos)
        .sum();
    let message = format!(
        "As you asked, we cancelled: {}.\n\nCancellation fee: {}. If you paid more than you owe now, we'll contact you \
         about it.",
        names.join(", "),
        pesos(fee)
    );
    let subject = if booking.state() == SeatState::Cancelled {
        "Your booking is cancelled"
    } else {
        "Your booking has fewer guests now"
    };

    tell_customer(actor, &booking, subject, message).await
}

async fn tell_customer(actor: &User, booking: &Booking, subject: &str, message: String) -> laravel::Result<()> {
    let email = NewEmail {
        kind: GuestEmailKind::Message,
        subject: subject.to_owned(),
        message,
        once_key: None,
    };
    guest_emails::queue(Some(actor), booking, email).await?;

    Ok(())
}

/// A request has its answer once everyone in it is cancelled, however that happened.
pub async fn settle(actor: Option<&User>, booking_id: u64) -> laravel::Result<()> {
    let Some(request) = pending(booking_id).await? else {
        return Ok(());
    };
    let booking = Booking::query()
        .with(Booking::guests)
        .filter(Booking::id.eq(booking_id))
        .first_or_fail()
        .await?;

    if request.leaving(&booking.guests).is_empty() {
        decide(actor, request, CancellationRequestStatus::Accepted, None).await?;
    }

    Ok(())
}

async fn decide(
    actor: Option<&User>,
    mut request: CancellationRequest,
    status: CancellationRequestStatus,
    dismissal_reason: Option<&str>,
) -> laravel::Result<()> {
    update!(request {
        status: status,
        dismissal_reason: dismissal_reason,
        decided_by: actor.map(|actor| actor.id),
        decided_at: laravel::now(),
    })
    .await
}

pub async fn pending(booking_id: u64) -> laravel::Result<Option<CancellationRequest>> {
    CancellationRequest::query()
        .filter(
            CancellationRequest::booking_id.eq(booking_id)
                & CancellationRequest::status.eq(CancellationRequestStatus::Pending),
        )
        .first()
        .await
}

async fn lock_pending(id: u64) -> laravel::Result<(Booking, CancellationRequest)> {
    let booking_id = CancellationRequest::find(id).await?.or_abort(404)?.booking_id;
    let (_, booking) = bookings::lock(booking_id).await?;
    let request = CancellationRequest::find(id).await?.or_abort(404)?;

    if request.status != CancellationRequestStatus::Pending {
        invalid!(status => "This request already has an answer.");
    }

    Ok((booking, request))
}
