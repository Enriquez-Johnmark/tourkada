use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

pub async fn store(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actions::staff::resend_invitation(&actor, user.id).await?;
    inertia::flash("toast", format!("New invitation sent to {}.", user.email))?;

    Ok(Redirect::back())
}
