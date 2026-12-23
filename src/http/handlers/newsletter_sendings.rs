use laravel::inertia;
use laravel::prelude::*;

use crate::actions::news;
use crate::models::{Newsletter, User};

pub async fn store(Authenticated(actor): Authenticated<User>, newsletter: Newsletter) -> laravel::Result<Redirect> {
    let recipients = news::send(&actor, newsletter.id).await?;
    let people = if recipients == 1 { "person" } else { "people" };
    inertia::flash("toast", format!("On its way to {recipients} {people}."))?;

    Ok(Redirect::back())
}
