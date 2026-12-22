use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::{companies, packages, setup};
use crate::models::{PortalPolicy, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.can(PortalPolicy::manage_companies, ()).await? {
        return Ok(redirect!(companies::index).into_response());
    }

    if user.can(PortalPolicy::manage_company, ()).await? && !setup::missing_steps().await?.is_empty() {
        return Ok(redirect!(setup::show).into_response());
    }

    if user.can(PortalPolicy::manage_packages, ()).await? {
        return Ok(redirect!(packages::index).into_response());
    }

    Ok(inertia::render("Home", props! {}).into_response())
}
