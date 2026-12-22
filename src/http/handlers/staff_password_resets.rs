use laravel::auth::Passwords;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::audit;
use crate::models::{AuditAction, User};

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    passwords: Passwords<User>,
    user: User,
) -> laravel::Result<Redirect> {
    if !user.is_active() {
        invalid!(staff => "Only active staff can be sent a password link.");
    }

    passwords.send_reset_link(&user.email).await?;
    audit::event(&actor, AuditAction::StaffPasswordResetSent, &user).await?;
    inertia::flash("toast", format!("Password link sent to {}.", user.email))?;

    Ok(Redirect::back())
}
