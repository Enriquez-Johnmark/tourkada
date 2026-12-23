use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payments;
use crate::http::handlers::payments::PaymentForm;
use crate::models::{Booking, User};

/// Write down money that the company sent back. Tourkada sends none itself.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<PaymentForm>,
) -> laravel::Result<Redirect> {
    payments::refund(&actor, booking.id, form.read()).await?;
    inertia::flash("toast", "Refund added, and the guest hears about it.")?;

    Ok(Redirect::back())
}
