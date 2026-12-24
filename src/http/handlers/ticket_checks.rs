use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::payments;
use crate::actions::rooms;
use crate::actions::tickets::{self, Refusal};
use crate::actions::waivers;
use crate::http::handlers::check_ins;
use crate::http::handlers::public::my_bookings;
use crate::models::{Booking, Departure, PortalPolicy, User};

#[laravel::query]
pub struct TicketQuery {
    /// The code on a ticket fills it in, and a guide can type it.
    #[default]
    reference: String,
}

/// What a guide sees after scanning a ticket: the guests to mark, or why it isn't good.
pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<TicketQuery>) -> laravel::Result<Page> {
    let reference = my_bookings::tidy(&query.reference);
    let booking = Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(Booking::reference.eq(&reference))
        .first()
        .await?;
    let refusal = match &booking {
        Some(booking) => tickets::refusal(&user, booking).await?,
        None => (!reference.is_empty()).then_some(Refusal::Unknown),
    };
    let good: Option<Value> = match booking.filter(|_| refusal.is_none()) {
        Some(booking) => Some(json!({
                    "departure_id": booking.departure_id,
                    "title": booking.departure.tour_package.title,
                    "booking": check_ins::listed(
        &booking,
        &rooms::of(&booking.departure).await?,
        &waivers::of(&booking.departure.tour_package, [&booking]).await?,
        payments::takes().await?,
        ).await?,
                })),
        None => None,
    };

    Ok(inertia::render(
        "departures/TicketCheck",
        props! {
            "reference" => reference,
            "refusal" => refusal,
            "ticket" => good,
            "is_manager" => user.can(PortalPolicy::manage_packages, ()).await?,
        },
    ))
}
