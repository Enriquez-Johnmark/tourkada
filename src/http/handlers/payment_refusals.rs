use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payments;
use crate::models::{Payment, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct RefusalForm {
    #[validate(required, max_length(500))]
    pub reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    payment: Payment,
    Valid(form): Valid<RefusalForm>,
) -> laravel::Result<Redirect> {
    payments::refuse(&actor, payment.id, &form.reason).await?;
    inertia::flash("toast", "Refused. The guest can send it again.")?;

    Ok(Redirect::back())
}
