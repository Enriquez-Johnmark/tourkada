use laravel::inertia;
use laravel::prelude::*;

use crate::actions::guest_emails;
use crate::http::handlers::departure_emails::chosen;
use crate::models::{Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct MessageForm {
    #[validate(required, max_items(1000), distinct, label = "bookings")]
    booking_ids: Vec<u64>,
    #[validate(required, max_length(150))]
    subject: String,
    #[validate(required, max_length(5000))]
    message: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<MessageForm>,
) -> laravel::Result<Redirect> {
    let bookings = chosen(&departure, &form.booking_ids).await?;
    let sent = guest_emails::message(&actor, &bookings, &form.subject, &form.message).await?;
    let skipped = bookings.len() - sent;

    inertia::flash(
        "toast",
        if skipped == 0 {
            format!("Messages on their way: {sent}.")
        } else {
            format!("Messages on their way: {sent}. Skipped: {skipped}, without an email address.")
        },
    )?;

    Ok(Redirect::back())
}
