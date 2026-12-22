use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::booking_cancellations::CancellationForm;
use crate::models::{Booking, Guest, User};

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    guest: Guest,
    Valid(form): Valid<CancellationForm>,
) -> laravel::Result<Redirect> {
    actions::bookings::cancel(Some(&actor), booking.id, Some(&[guest.id]), form.asked_on, &form.reason).await?;
    inertia::flash("toast", "Guest cancelled. The seat is free.")?;

    Ok(Redirect::back())
}
