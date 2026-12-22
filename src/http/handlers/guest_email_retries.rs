use laravel::inertia;
use laravel::prelude::*;

use crate::actions::guest_emails;
use crate::models::GuestEmail;

pub async fn store(email: GuestEmail) -> laravel::Result<Redirect> {
    guest_emails::retry(email.id).await?;
    inertia::flash("toast", "Trying to send the email again.")?;

    Ok(Redirect::back())
}
