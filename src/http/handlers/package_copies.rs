use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::packages;
use crate::models::{TourPackage, User};

pub async fn store(Authenticated(actor): Authenticated<User>, package: TourPackage) -> laravel::Result<Redirect> {
    let copy = actions::packages::copy(&actor, package.id).await?;
    inertia::flash(
        "toast",
        format!("This is a copy of {}. Give it a name of its own.", package.title),
    )?;

    Ok(redirect!(packages::edit, &copy))
}
