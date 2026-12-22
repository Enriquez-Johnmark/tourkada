use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time;
use serde_json::{Value, json};

use crate::models::{AffiliateCode, Booking, Departure, SeatState, User};
use crate::philippine_time;

/// Every customer the agent sent. Someone else's booking that used their code shows no reference and no names.
pub async fn index(Authenticated(agent): Authenticated<User>) -> laravel::Result<Page> {
    let codes = AffiliateCode::query()
        .filter(AffiliateCode::agent_id.eq(agent.id))
        .order_by(AffiliateCode::is_active.desc())
        .order_by(AffiliateCode::code.asc())
        .get()
        .await?;
    let sent = || {
        Booking::query().filter(
            Booking::agent_id.eq(agent.id) | Booking::affiliate_code.exists_where(AffiliateCode::agent_id.eq(agent.id)),
        )
    };
    let points: Option<i64> = sent().sum(Booking::agent_points).await?;
    let now = time::Timestamp::now();
    let referrals = sent()
        .with((
            Booking::guests,
            Booking::affiliate_code,
            Booking::departure.with(Departure::tour_package),
        ))
        .order_by(Booking::id.desc())
        .paginate(25)
        .await?
        .map(|booking| {
            let is_own = booking.agent_id == Some(agent.id);
            let guests = booking
                .guests
                .iter()
                .filter(|guest| matches!(guest.state_at(now), SeatState::Confirmed | SeatState::Held))
                .count();

            json!({
                "id": booking.id,
                "own_reference": is_own.then_some(&booking.reference),
                "code": booking.affiliate_code.as_ref().map(|code| &code.code),
                "title": booking.departure.tour_package.title,
                "departs_on": booking.departure.departs_on,
                "guests": guests,
                "state": booking.state(),
                "points": booking.agent_points,
            })
        });
    let today = philippine_time::today()?;
    let codes: Vec<Value> = codes
        .iter()
        .map(|code| {
            json!({
                "code": code.code,
                "is_active": code.is_active,
                "discount": code.discount_on(today),
                "ends_on": code.ends_on,
            })
        })
        .collect();

    Ok(inertia::render(
        "agent/Referrals",
        props! { "codes" => codes, "points" => points.unwrap_or(0), "referrals" => referrals },
    ))
}
