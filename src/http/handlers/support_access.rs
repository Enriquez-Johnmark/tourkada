use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

/// The layout shows whether support may come in, on every page.
pub async fn show() -> Page {
    inertia::render("settings/Support", props! {})
}

pub async fn store(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    actions::support::allow(&actor).await?;
    inertia::flash("toast", "Tourkada support can open your account for 24 hours.")?;

    Ok(redirect!(show))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    actions::support::stop(&actor).await?;
    inertia::flash(
        "toast",
        "Support access is closed, and nobody from Tourkada is in your account.",
    )?;

    Ok(redirect!(show))
}
