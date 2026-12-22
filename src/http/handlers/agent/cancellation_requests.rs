use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::book_as_agent))]
pub struct CancellationRequestForm {
    #[validate(required, label = "guests")]
    guest_ids: Vec<u64>,
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(agent): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<CancellationRequestForm>,
) -> laravel::Result<Redirect> {
    actions::cancellation_requests::ask(Some(&agent), booking.id, &form.guest_ids, &form.reason).await?;
    inertia::flash(
        "toast",
        "The company has your request. The seats stay booked until they answer.",
    )?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(agent): Authenticated<User>, booking: Booking) -> laravel::Result<Redirect> {
    actions::cancellation_requests::withdraw(Some(&agent), booking.id).await?;
    inertia::flash("toast", "Request withdrawn. The booking stays as it was.")?;

    Ok(Redirect::back())
}
