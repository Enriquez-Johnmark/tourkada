use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::connection;
use crate::http::handlers::sessions;
use crate::mail::{PasswordLink, Sender};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

pub async fn store(passwords: Passwords<User>, input: ValidRequest<ForgotPassword>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    if rate_limit::attempt(
        &format!("forgot-password:{}", connection::of(&request)),
        Limit::per_minute(10),
    )
    .await?
    .is_err()
    {
        invalid!(email => "There were too many tries from your connection. Wait a minute.");
    }

    // The answer stays the same, so it doesn't say whether the address has an account...
    if rate_limit::attempt(
        &format!("password-links:{}:{}", request.host(), form.email),
        Limit::per_day(5),
    )
    .await?
    .is_ok()
    {
        send_link(&passwords, &form.email).await?;
    }

    Ok(Redirect::back().with(
        "status",
        "If that email has an account, we've sent it a link to choose a new password.",
    ))
}

/// Email a password link in the name of the site the request is for.
pub async fn send_link(passwords: &Passwords<User>, email: &str) -> laravel::Result<()> {
    passwords
        .send_reset_link_with(email, async |user, token| {
            let sender = Sender::to(&user).await?;
            let url = route!(edit, token = &token, email = email)?;
            let name = user.name.clone();

            mail::to(&user).queue(PasswordLink { sender, name, url }).await
        })
        .await?;

    Ok(())
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("auth/ResetPassword", props! { "token" => token, "email" => email })
}

pub async fn update(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    let mut user = passwords.reset(&form.email, &form.token, &form.password).await?;

    if !user.has_accepted_invitation() {
        update!(user {
            email_verified_at: laravel::now()
        })
        .await?;
    }

    Ok(redirect!(sessions::create).with("status", "Your password has been changed. You can sign in now."))
}
