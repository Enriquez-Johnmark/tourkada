use laravel::inertia;
use laravel::prelude::*;

use crate::actions::guest_emails;
use crate::http::handlers::departure_emails::chosen;
use crate::models::{Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ConfirmationEmailsForm {
    #[validate(required, max_items(1000), distinct, label = "bookings")]
    booking_ids: Vec<u64>,
    /// Send it to people who already have one, too.
    #[serde(default)]
    again: bool,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<ConfirmationEmailsForm>,
) -> laravel::Result<Redirect> {
    let bookings = chosen(&departure, &form.booking_ids).await?;
    let sent = guest_emails::confirm(&actor, &bookings, form.again).await?;
    let skipped = bookings.len() - sent;

    inertia::flash(
        "toast",
        if skipped == 0 {
            format!("Confirmations on their way: {sent}.")
        } else {
            format!("Confirmations on their way: {sent}. Skipped: {skipped}, for the reasons shown below.")
        },
    )?;

    Ok(Redirect::back())
}
