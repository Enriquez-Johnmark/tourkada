use laravel::auth::events::{LoggedIn, LoggedOut, LoginFailed, LoginThrottled, PasswordReset};
use laravel::context;
use laravel::event::{Event, listener};

use crate::actions::audit;
use crate::http::handlers::two_step_challenges::PASSED;
use crate::models::{AuditAction, User};

// These run inside the request's transaction, where the database knows which company the entry belongs to.

#[listener(at_dispatch)]
pub async fn record_login(event: Event<LoggedIn<User>>) -> laravel::Result<()> {
    let action = if event.user.suspended_at.is_some() {
        AuditAction::LoginBlocked
    } else if event.user.has_two_step() && !event.remember && context::get_hidden::<bool>(PASSED).is_none() {
        AuditAction::TwoStepAsked
    } else {
        AuditAction::LoggedIn
    };

    audit::access(action, Some(&event.user), &event.user.email).await
}

#[listener(at_dispatch)]
pub async fn record_failed_login(event: Event<LoginFailed<User>>) -> laravel::Result<()> {
    // The person isn't proven to be this user, so the entry names only the address they typed...
    audit::access(AuditAction::LoginFailed, None, &event.login).await
}

#[listener(at_dispatch)]
pub async fn record_throttled_login(event: Event<LoginThrottled>) -> laravel::Result<()> {
    audit::access(AuditAction::LoginThrottled, None, &event.login).await
}

#[listener(at_dispatch)]
pub async fn record_logout(event: Event<LoggedOut<User>>) -> laravel::Result<()> {
    audit::access(AuditAction::LoggedOut, Some(&event.user), &event.user.email).await
}

#[listener(at_dispatch)]
pub async fn record_password_reset(event: Event<PasswordReset<User>>) -> laravel::Result<()> {
    audit::access(AuditAction::PasswordReset, Some(&event.user), &event.user.email).await
}
