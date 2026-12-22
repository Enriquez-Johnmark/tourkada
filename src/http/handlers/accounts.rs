use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct AccountForm {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn edit() -> Page {
    inertia::render("account/Edit", props! {})
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<AccountForm>,
) -> laravel::Result<Redirect> {
    actions::staff::rename(&user, &form.name).await?;
    inertia::flash("toast", "Name saved.")?;

    Ok(redirect!(edit))
}
