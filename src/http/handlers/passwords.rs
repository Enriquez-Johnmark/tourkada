use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::mail::PasswordLink;
use crate::models::User;
use crate::tenancy;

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

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    send_link(&passwords, &form.email).await?;

    Ok(Redirect::back().with(
        "status",
        "If that email has an account, we've sent it a link to choose a new password.",
    ))
}

/// Email a password link in the name of the site the request is for.
pub async fn send_link(passwords: &Passwords<User>, email: &str) -> laravel::Result<()> {
    passwords
        .send_reset_link_with(email, async |user, token| {
            let (company, from) = if user.is_platform_admin() {
                let config = laravel::config();
                (config.app.name.clone(), config.mail.from.clone())
            } else {
                let company = tenancy::company().await?;
                let from = company.sender();
                (company.name, from)
            };
            let url = route!(edit, token = &token, email = email)?;
            let name = user.name.clone();

            mail::to(&user)
                .queue(PasswordLink {
                    company,
                    name,
                    url,
                    from,
                })
                .await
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
