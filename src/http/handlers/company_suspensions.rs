use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Company, User};

pub async fn store(Authenticated(actor): Authenticated<User>, company: Company) -> laravel::Result<Redirect> {
    actions::companies::suspend(&actor, company.id).await?;
    inertia::flash(
        "toast",
        format!("{} is suspended. Nobody can open its site.", company.name),
    )?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, company: Company) -> laravel::Result<Redirect> {
    actions::companies::reinstate(&actor, company.id).await?;
    inertia::flash("toast", format!("{} is active again.", company.name))?;

    Ok(Redirect::back())
}
