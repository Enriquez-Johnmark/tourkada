use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Company, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_companies))]
pub struct AdminForm {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    company: Company,
    Valid(form): Valid<AdminForm>,
) -> laravel::Result<Redirect> {
    actions::companies::invite_admin(&actor, &company, &form.name, &form.email).await?;
    inertia::flash("toast", format!("Invitation sent to {}.", form.email))?;

    Ok(Redirect::back())
}
