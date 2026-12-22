use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::audit;
use crate::http::handlers::accounts;
use crate::models::{AuditAction, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordForm {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Changing the password signs this person out on every other device.
pub async fn update(auth: Auth<User>, Valid(form): Valid<PasswordForm>) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;
    auth.update_password(&form.password).await?;
    audit::access(AuditAction::PasswordChanged, Some(&user), &user.email).await?;
    inertia::flash("toast", "Password changed. Your other devices are signed out.")?;

    Ok(redirect!(accounts::edit))
}
