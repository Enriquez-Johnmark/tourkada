use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::models::{Booking, PortalPolicy, User};
use crate::philippine_time;

#[laravel::input]
#[validate(authorize(PortalPolicy::book_as_agent))]
pub struct AgentCancellationForm {
    #[validate(required, max_length(500))]
    reason: String,
}

/// Give back seats that nobody confirmed. A confirmed booking may have a fee, so the company cancels it.
pub async fn store(
    Authenticated(agent): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<AgentCancellationForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let (_, booking) = actions::bookings::lock(booking.id).await?;

        if booking.has_confirmed_guest() {
            invalid!(status => "The company has confirmed this booking. Use Ask to cancel instead.");
        }

        let today = philippine_time::today()?;

        // Boxed, because one large transaction inside another can overflow the stack...
        Box::pin(actions::bookings::cancel(
            Some(&agent),
            booking.id,
            None,
            today,
            &form.reason,
        ))
        .await
    })
    .await?;
    inertia::flash("toast", "Booking cancelled. The seats are free.")?;

    Ok(Redirect::back())
}
