use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payments;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ExceptionForm {
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<ExceptionForm>,
) -> laravel::Result<Redirect> {
    payments::except(&actor, booking.id, &form.reason).await?;
    inertia::flash("toast", "These guests can join. What they owe stays on the booking.")?;

    Ok(Redirect::back())
}
