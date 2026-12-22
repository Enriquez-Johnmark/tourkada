use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{MoveRequest, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct RefusalForm {
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    move_request: MoveRequest,
    Valid(form): Valid<RefusalForm>,
) -> laravel::Result<Redirect> {
    actions::move_requests::refuse(&actor, move_request.id, &form.reason).await?;
    inertia::flash("toast", "Request refused. The customer gets an email with your reason.")?;

    Ok(Redirect::back())
}
