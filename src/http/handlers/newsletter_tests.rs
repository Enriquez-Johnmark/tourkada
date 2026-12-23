use laravel::inertia;
use laravel::mail;
use laravel::prelude::*;

use crate::actions::news;
use crate::mail::News;
use crate::models::{Newsletter, User};

/// Send it only to the person who asks, to see how it looks in an inbox.
pub async fn store(Authenticated(actor): Authenticated<User>, newsletter: Newsletter) -> laravel::Result<Redirect> {
    let packages = news::packages(&newsletter).await?;
    mail::to(&actor)
        .queue(News::of(&newsletter, &packages, None).await?)
        .await?;
    inertia::flash("toast", format!("Sent to {}.", actor.email))?;

    Ok(Redirect::back())
}
