use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Guest, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct OverrideForm {
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    guest: Guest,
    Valid(form): Valid<OverrideForm>,
) -> laravel::Result<Redirect> {
    actions::check_ins::override_no_show(&actor, guest.id, &form.reason).await?;
    inertia::flash("toast", "No-show overridden. It costs the guest nothing.")?;

    Ok(Redirect::back())
}
