use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::two_step::{self, PasswordForm};
use crate::models::User;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(_): Valid<PasswordForm>,
) -> laravel::Result<Redirect> {
    let codes = actions::two_step::renew_recovery_codes(user.id).await?;
    inertia::flash("recovery_codes", codes)?;

    Ok(redirect!(two_step::show))
}
