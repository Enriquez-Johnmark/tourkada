use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{audit, bookings};
use crate::models::{
    AffiliateCode, AuditAction, Booking, Departure, Discount, DiscountRequest, DiscountRequestStatus, Guest, Role,
    SeatState, User,
};

/// The largest share of a price that a Manager may take off by themselves.
const MANAGER_PERCENT: i64 = 10;

/// The code as its agent shares it, if it still works.
pub async fn active_code(code: &str) -> laravel::Result<Option<AffiliateCode>> {
    let found = AffiliateCode::query()
        .with(AffiliateCode::agent)
        .filter(AffiliateCode::code.eq(code.trim().to_uppercase()) & AffiliateCode::is_active.eq(true))
        .first()
        .await?
        .filter(|code| code.agent.role == Role::Agent && code.agent.is_active());

    Ok(found)
}

/// Find the code a customer gave. An agent may only use codes of their own.
pub async fn find_code(code: &str, actor: Option<&User>) -> laravel::Result<AffiliateCode> {
    let found = active_code(code)
        .await?
        .filter(|code| actor.is_none_or(|actor| actor.role != Role::Agent || code.agent_id == actor.id));
    let Some(found) = found else {
        invalid!(affiliate_code => "No active code matches this one. Check the spelling, or leave it empty.");
    };

    Ok(found)
}

/// Ask for a discount on one's own booking. Nothing changes until `approve`.
pub async fn request(agent: &User, booking_id: u64, discount: Discount, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (departure, booking) = bookings::lock(booking_id).await?;

        if booking.state() == SeatState::Cancelled || !departure.is_upcoming()? {
            invalid!(status => "This booking can't get a discount any more.");
        }

        let is_waiting = DiscountRequest::query()
            .filter(
                DiscountRequest::booking_id.eq(booking.id) & DiscountRequest::status.eq(DiscountRequestStatus::Pending),
            )
            .exists()
            .await?;

        if is_waiting {
            invalid!(status => "You already asked for a discount. Wait until the company answers.");
        }

        create!(DiscountRequest {
            booking_id: booking.id,
            agent_id: agent.id,
            discount: discount,
            reason: reason,
        })
        .await?;

        audit::changed(
            Some(agent),
            AuditAction::DiscountRequested,
            &booking,
            None,
            json!({ "discount": discount, "reason": reason }),
        )
        .await
    })
    .await
}

pub async fn approve(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (departure, mut booking, mut request) = lock_pending(actor, id).await?;

        // The agent already has their points for the old total...
        if departure.status.is_final() {
            invalid!(status => format!("This departure is {}, so the price can't change.", departure.status.word()));
        }

        let discount = *request.discount;
        let left: Vec<&Guest> = booking
            .guests
            .iter()
            .filter(|guest| guest.cancelled_at.is_none())
            .collect();

        if left.is_empty() {
            invalid!(status => "This booking is cancelled.");
        }

        let is_large = left
            .iter()
            .any(|guest| discount.off(guest.price_centavos) * 100 > guest.price_centavos * MANAGER_PERCENT);

        if is_large && !actor.is_admin() {
            invalid!(status => format!("This is more than {MANAGER_PERCENT}% of the price, so an Admin has to approve it."));
        }

        let before = booking.approved_discount.as_deref().copied();
        let total_before = booking.total();
        update!(request {
            status: DiscountRequestStatus::Approved,
            decided_by: actor.id,
            decided_at: laravel::now(),
        })
        .await?;
        update!(booking { approved_discount: discount }).await?;

        audit::changed(
            Some(actor),
            AuditAction::DiscountApproved,
            &booking,
            Some(json!({ "discount": before, "total_centavos": total_before })),
            json!({ "discount": discount, "total_centavos": booking.total() }),
        )
        .await
    })
    .await
}

pub async fn refuse(actor: &User, id: u64, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (_, booking, mut request) = lock_pending(actor, id).await?;
        update!(request {
            status: DiscountRequestStatus::Refused,
            refusal_reason: reason,
            decided_by: actor.id,
            decided_at: laravel::now(),
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::DiscountRefused,
            &booking,
            None,
            json!({ "discount": request.discount, "reason": reason }),
        )
        .await
    })
    .await
}

/// Lock the booking first, as every other change to it does. Then nobody else can answer the request.
async fn lock_pending(actor: &User, id: u64) -> laravel::Result<(Departure, Booking, DiscountRequest)> {
    let booking_id = DiscountRequest::find(id).await?.or_abort(404)?.booking_id;
    let (departure, booking) = bookings::lock(booking_id).await?;
    let request = DiscountRequest::find(id).await?.or_abort(404)?;

    // Someone who was an agent and works here now...
    if request.agent_id == actor.id {
        invalid!(status => "You asked for this discount yourself. Someone else has to answer.");
    }

    if request.status != DiscountRequestStatus::Pending {
        invalid!(status => "Someone already answered this request.");
    }

    Ok((departure, booking, request))
}
