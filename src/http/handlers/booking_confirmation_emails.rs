use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::guest_emails::{self, Unreachable};
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ConfirmationEmailForm {
    /// Send it to someone who already has one.
    #[serde(default)]
    again: bool,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    mut booking: Booking,
    Valid(form): Valid<ConfirmationEmailForm>,
) -> laravel::Result<Redirect> {
    booking.load((Booking::guests, Booking::agent)).await?;

    match guest_emails::problem(&booking) {
        Some(Unreachable::NotConfirmed) => invalid!(status => "Confirm this booking before you send its confirmation."),
        Some(Unreachable::NoAddress) => invalid!(status => "Add an email address to the lead guest first."),
        None => {}
    }

    if guest_emails::confirm(&actor, &[booking], form.again).await? == 0 {
        invalid!(status => "The confirmation was already sent. Reload the page to send it again.");
    }

    inertia::flash("toast", "The confirmation is on its way.")?;

    Ok(Redirect::back())
}
