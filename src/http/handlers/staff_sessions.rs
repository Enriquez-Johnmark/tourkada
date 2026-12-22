use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actions::staff::sign_out_everywhere(&actor, user.id).await?;
    inertia::flash("toast", format!("{} was signed out on every device.", user.name))?;

    Ok(Redirect::back())
}
