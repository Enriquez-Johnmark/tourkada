use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{CancellationRequest, User};

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    cancellation_request: CancellationRequest,
) -> laravel::Result<Redirect> {
    actions::cancellation_requests::accept(&actor, cancellation_request.id).await?;
    inertia::flash("toast", "Cancelled as asked. The seats are free.")?;

    Ok(Redirect::back())
}
