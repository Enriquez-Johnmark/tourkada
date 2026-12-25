use laravel::inertia;
use laravel::prelude::*;

use crate::actions::invoices;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ExemptionForm {
    #[validate(required, max_length(300))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<ExemptionForm>,
) -> laravel::Result<Redirect> {
    invoices::excuse(&actor, booking.id, Some(&form.reason)).await?;
    inertia::flash("toast", "Off the list of invoices to write.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, booking: Booking) -> laravel::Result<Redirect> {
    invoices::excuse(&actor, booking.id, None).await?;
    inertia::flash("toast", "This booking needs an invoice again.")?;

    Ok(Redirect::back())
}
