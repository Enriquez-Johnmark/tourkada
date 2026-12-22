use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Company, User};

pub async fn store(Authenticated(actor): Authenticated<User>, company: Company) -> laravel::Result<Redirect> {
    actions::companies::close(&actor, company.id).await?;
    inertia::flash("toast", format!("{} is closed. Its records are kept.", company.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, company: Company) -> laravel::Result<Redirect> {
    actions::companies::reopen(&actor, company.id).await?;
    inertia::flash("toast", format!("{} is open again.", company.name))?;

    Ok(Redirect::back())
}
