use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ConfirmationForm {
    #[validate(max_length(500), label = "reason")]
    over_capacity_reason: Option<String>,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<ConfirmationForm>,
) -> laravel::Result<Redirect> {
    actions::bookings::confirm(&actor, booking.id, form.over_capacity_reason.as_deref()).await?;
    inertia::flash("toast", "Booking confirmed.")?;

    Ok(Redirect::back())
}
