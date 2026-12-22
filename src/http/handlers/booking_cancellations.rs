use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct CancellationForm {
    /// The day the guest asked, which can be before someone at the company typed it in.
    #[validate(required, label = "day")]
    pub asked_on: Date,
    #[validate(required, max_length(500))]
    pub reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<CancellationForm>,
) -> laravel::Result<Redirect> {
    actions::bookings::cancel(Some(&actor), booking.id, None, form.asked_on, &form.reason).await?;
    inertia::flash("toast", "Booking cancelled. Its seats are free.")?;

    Ok(Redirect::back())
}
