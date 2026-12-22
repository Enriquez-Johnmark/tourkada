use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::actions::audit;
use crate::connection;
use crate::http::handlers::{home, two_step_challenges};
use crate::http::middleware::ACCESS_VERSION;
use crate::models::{AuditAction, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, session: Session, input: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    // One password tried on many accounts passes the limit of each account...
    if rate_limit::attempt(&format!("sign-in:{}", connection::of(&request)), Limit::per_minute(20))
        .await?
        .is_err()
    {
        audit::access(AuditAction::LoginThrottled, None, &form.email).await?;
        invalid!(email => "There were too many tries from your connection. Wait a minute.");
    }

    // A "keep me signed in" cookie would skip the code, so it has to wait until the code is right...
    let asks_for_code = User::query()
        .filter(User::email.eq(&form.email))
        .first()
        .await?
        .is_some_and(|user| user.has_two_step());

    auth.attempt(&form.email, &form.password)
        .remember(form.remember && !asks_for_code)
        .throttle(Limit::per_minute(5))
        .await?;

    let user = auth.user().await?.or_abort(401)?;

    if user.suspended_at.is_some() {
        auth.logout_current_device().await?;
        invalid!(email => "This account is suspended. Please speak to an Admin.");
    }

    if user.has_two_step() {
        return two_step_challenges::ask(&auth, &session, &user, form.remember).await;
    }

    session.put(ACCESS_VERSION, user.access_version);

    Ok(Redirect::intended(home::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia::clear_history()?;

    Ok(redirect!(create))
}
