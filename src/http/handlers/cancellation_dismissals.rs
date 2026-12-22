use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{CancellationRequest, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct DismissalForm {
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    cancellation_request: CancellationRequest,
    Valid(form): Valid<DismissalForm>,
) -> laravel::Result<Redirect> {
    actions::cancellation_requests::dismiss(&actor, cancellation_request.id, &form.reason).await?;
    inertia::flash("toast", "Request dismissed. The booking stays as it was.")?;

    Ok(Redirect::back())
}
