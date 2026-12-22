use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::bookings::philippine_moment;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct HoldForm {
    #[validate(required, date_format("%Y-%m-%dT%H:%M"), label = "deadline")]
    hold_until: String,
    #[validate(max_length(500), label = "reason")]
    over_capacity_reason: Option<String>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<HoldForm>,
) -> laravel::Result<Redirect> {
    let until = philippine_moment(&form.hold_until)?;
    actions::bookings::hold(&actor, booking.id, Some(until), form.over_capacity_reason.as_deref()).await?;
    inertia::flash("toast", "The seats are held.")?;

    Ok(Redirect::back())
}
