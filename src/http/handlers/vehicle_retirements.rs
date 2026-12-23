use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{User, Vehicle};

pub async fn store(Authenticated(actor): Authenticated<User>, vehicle: Vehicle) -> laravel::Result<Redirect> {
    actions::vehicles::retire(&actor, vehicle.id, Some(laravel::now().timestamp())).await?;
    inertia::flash("toast", format!("{} is out of use.", vehicle.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, vehicle: Vehicle) -> laravel::Result<Redirect> {
    actions::vehicles::retire(&actor, vehicle.id, None).await?;
    inertia::flash("toast", format!("{} is in use again.", vehicle.name))?;

    Ok(Redirect::back())
}
