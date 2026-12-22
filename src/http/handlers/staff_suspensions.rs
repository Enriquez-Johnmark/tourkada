use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

pub async fn store(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actions::staff::suspend(&actor, user.id).await?;
    inertia::flash("toast", format!("{} is suspended and signed out.", user.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actions::staff::reinstate(&actor, user.id).await?;
    inertia::flash("toast", format!("{} can sign in again.", user.name))?;

    Ok(Redirect::back())
}
