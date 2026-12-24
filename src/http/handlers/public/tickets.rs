use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{pickups, tickets, waivers};
use crate::http::handlers::public::my_bookings;
use crate::models::{Booking, Departure, PortalPolicy, SeatState, User};
use crate::qr;

/// The ticket, from the link in an email. It always shows how the booking is now.
pub async fn show(Params((_, id)): Params<(String, u64)>) -> laravel::Result<Page> {
    let booking = of_link(id).await?;
    let now = laravel::now().timestamp();
    let is_valid = tickets::is_valid(&booking)?;
    let mut guests: Vec<_> = booking
        .guests
        .iter()
        .filter(|guest| guest.state_at(now) == SeatState::Confirmed)
        .collect();
    guests.sort_by_key(|guest| (!guest.is_lead, guest.id));
    let guests: Vec<Value> = guests.iter().map(|guest| json!(guest.name())).collect();

    Ok(inertia::render(
        "public/Ticket",
        props! {
            "reference" => &booking.reference,
            "is_valid" => is_valid,
            "code" => if is_valid { Some(qr::svg(&tickets::scan_url(&booking).await?)?) } else { None },
            "guests" => if is_valid { guests } else { Vec::new() },
            "pickup" => pickups::of(&booking, &booking.departure)?,
            "ride" => pickups::ride_of(&booking, &booking.departure),
            "trip" => my_bookings::trip(&booking.departure),
            "waiver_url" => waivers::link(&booking).await?,
            "calendar_url" => if is_valid { Some(tickets::calendar_link(&booking).await?) } else { None },
        },
    ))
}

/// Where the code on a ticket leads. Staff see whether it's good, and anyone else can look the booking up.
pub async fn scan(Params(reference): Params<String>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let reference = my_bookings::tidy(&reference);
    let is_staff = match auth.user().await? {
        Some(user) => user.can(PortalPolicy::run_trips, ()).await?,
        None => false,
    };

    if is_staff {
        return Ok(Redirect::to(format!("/ticket-checks?reference={reference}")));
    }

    Ok(Redirect::to(format!("/my-booking?reference={reference}")))
}

pub async fn of_link(id: u64) -> laravel::Result<Booking> {
    Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .filter(Booking::id.eq(id))
        .first()
        .await?
        .or_abort(404)
}
