use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::invalid;

use crate::http::handlers::home;
use crate::http::middleware::ACCESS_VERSION;
use crate::models::User;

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

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    let user = auth.user().await?.or_abort(401)?;

    if user.suspended_at.is_some() {
        auth.logout_current_device().await?;
        invalid!(email => "This account is suspended. Please speak to an Admin.");
    }

    session.put(ACCESS_VERSION, user.access_version);

    Ok(Redirect::intended(home::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia::clear_history()?;

    Ok(redirect!(create))
}
