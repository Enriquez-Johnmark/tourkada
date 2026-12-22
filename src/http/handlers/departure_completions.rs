use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Departure, User};

pub async fn store(Authenticated(actor): Authenticated<User>, departure: Departure) -> laravel::Result<Redirect> {
    actions::departures::complete(&actor, departure.id).await?;
    inertia::flash("toast", "The departure is completed.")?;

    Ok(Redirect::back())
}
