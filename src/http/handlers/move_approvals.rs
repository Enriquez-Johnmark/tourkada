use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{MoveRequest, User};

pub async fn store(Authenticated(actor): Authenticated<User>, move_request: MoveRequest) -> laravel::Result<Redirect> {
    actions::move_requests::approve(&actor, move_request.id).await?;
    inertia::flash("toast", "Moved to the new date. The customer gets an email.")?;

    Ok(Redirect::back())
}
