use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{TourPackage, User};

pub async fn store(Authenticated(actor): Authenticated<User>, package: TourPackage) -> laravel::Result<Redirect> {
    actions::packages::archive(&actor, package.id).await?;
    inertia::flash("toast", format!("{} is archived.", package.title))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, package: TourPackage) -> laravel::Result<Redirect> {
    actions::packages::restore(&actor, package.id).await?;
    inertia::flash("toast", format!("{} is restored as a draft.", package.title))?;

    Ok(Redirect::back())
}
