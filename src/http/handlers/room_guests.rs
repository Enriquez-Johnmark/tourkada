use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::rooms;
use crate::models::{Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct RoomingForm {
    #[validate(max_items(1000))]
    guests: Vec<Place>,
}

/// Where one guest sleeps. No room means that they don't have one.
#[laravel::input]
pub struct Place {
    #[validate(required)]
    guest_id: u64,
    room_id: Option<u64>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<RoomingForm>,
) -> laravel::Result<Redirect> {
    let places: Vec<_> = form
        .guests
        .iter()
        .map(|place| (place.guest_id, place.room_id))
        .collect();
    actions::rooms::assign(&actor, departure.id, &places).await?;
    inertia::flash("toast", "Rooms saved.")?;

    Ok(redirect!(rooms::index, &departure))
}
