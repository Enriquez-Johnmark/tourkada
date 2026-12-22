use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{TourPackage, User};

pub async fn store(Authenticated(actor): Authenticated<User>, package: TourPackage) -> laravel::Result<Redirect> {
    actions::packages::publish(&actor, package.id).await?;
    inertia::flash("toast", format!("{} is published.", package.title))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, package: TourPackage) -> laravel::Result<Redirect> {
    actions::packages::unpublish(&actor, package.id).await?;
    inertia::flash("toast", format!("{} is back to draft.", package.title))?;

    Ok(Redirect::back())
}
