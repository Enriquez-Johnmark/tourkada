use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::{AffiliateCode, AuditAction, Booking, Departure, Guest, User};

/// One point for every ₱100 that the guests who travelled paid.
const CENTAVOS_PER_POINT: i64 = 10_000;

/// Give agents their points for a departure that just ran. Call it in the transaction that completes the departure,
/// which happens once.
pub async fn give(actor: &User, departure: &Departure) -> laravel::Result<()> {
    let bookings = Booking::query()
        .with((
            Booking::guests,
            Booking::agent,
            Booking::affiliate_code.with(AffiliateCode::agent),
        ))
        .filter(
            Booking::departure_id.eq(departure.id)
                & (Booking::agent_id.is_not_null()
                    | Booking::affiliate_code.exists_where(AffiliateCode::agent_id.is_not_null())),
        )
        .order_by(Booking::id.asc())
        .get()
        .await?;

    for mut booking in bookings {
        let paid: i64 = booking
            .guests
            .iter()
            .filter(|guest| travelled(guest))
            .map(|guest| guest.price_centavos - booking.discount_on(guest.price_centavos))
            .sum();
        let points = paid / CENTAVOS_PER_POINT;
        let agent = booking
            .agent
            .as_ref()
            .or(booking.affiliate_code.as_ref().and_then(|code| code.agent.as_ref()))
            .map(|agent| agent.name.clone());

        update!(booking { agent_points: points }).await?;

        if points > 0 {
            audit::changed(
                Some(actor),
                AuditAction::PointsGiven,
                &booking,
                None,
                json!({ "agent": agent, "points": points }),
            )
            .await?;
        }
    }

    Ok(())
}

fn travelled(guest: &Guest) -> bool {
    guest.confirmed_at.is_some() && guest.cancelled_at.is_none() && guest.no_show_at.is_none()
}
