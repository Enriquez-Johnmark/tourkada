use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Departure, User};

pub async fn store(Authenticated(actor): Authenticated<User>, departure: Departure) -> laravel::Result<Redirect> {
    actions::departures::confirm(&actor, departure.id).await?;
    inertia::flash("toast", "The departure is confirmed. It will run.")?;

    Ok(Redirect::back())
}
