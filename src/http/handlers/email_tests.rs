use laravel::inertia;
use laravel::prelude::*;

use crate::actions::email_accounts;
use crate::http::handlers::email_accounts as pages;
use crate::models::User;

/// Send the test email again, to the Admin who asks.
pub async fn store(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    email_accounts::try_again(&actor).await?;
    inertia::flash("toast", format!("Sent to {}.", actor.email))?;

    Ok(redirect!(pages::edit))
}
