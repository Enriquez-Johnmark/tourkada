use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Booking, Guest, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct LeadGuestForm {}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    guest: Guest,
    Valid(_): Valid<LeadGuestForm>,
) -> laravel::Result<Redirect> {
    actions::bookings::choose_lead(&actor, booking.id, guest.id).await?;
    inertia::flash("toast", "Lead guest changed.")?;

    Ok(Redirect::back())
}
