use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actions::staff::reset_two_step(&actor, user.id).await?;
    inertia::flash("toast", format!("{} can sign in with only a password now.", user.name))?;

    Ok(Redirect::back())
}
