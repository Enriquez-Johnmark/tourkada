use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct CancellationForm {
    #[validate(required, max_length(500))]
    pub reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<CancellationForm>,
) -> laravel::Result<Redirect> {
    actions::bookings::cancel(&actor, booking.id, None, &form.reason).await?;
    inertia::flash("toast", "Booking cancelled. Its seats are free.")?;

    Ok(Redirect::back())
}
