use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::email_accounts;
use crate::models::{PortalPolicy, User};
use crate::smtp::{self, Service};
use crate::tenancy;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct EmailAccountForm {
    #[validate(required, email, max_length(200), label = "email address")]
    address: String,
    #[validate(required, max_length(200))]
    server: String,
    port: u16,
    #[validate(max_length(200), label = "user name")]
    username: Option<String>,
    #[validate(required, max_length(500))]
    password: String,
}

pub async fn edit(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "settings/Email",
        props! {
            "account" => email_accounts::account().await?,
            "sender" => company.sender().to_string(),
            "tester" => &actor.email,
            "ports" => smtp::PORTS,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<EmailAccountForm>,
) -> laravel::Result<Redirect> {
    let server = form.server.trim().to_lowercase();
    let is_test = smtp::is_test_server(&server);

    if !is_test && (!server.contains('.') || !server.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c))) {
        invalid!(server => "Enter only the server's name, such as smtp.example.com.");
    }

    if !is_test && !smtp::PORTS.contains(&form.port) {
        invalid!(port => "Choose one of the ports.");
    }

    // Google shows an app password in four groups, and people copy the spaces...
    let password = match server.as_str() {
        "smtp.gmail.com" => form.password.replace(char::is_whitespace, ""),
        _ => form.password,
    };
    email_accounts::save(
        &actor,
        Service {
            username: form.username.unwrap_or_else(|| form.address.clone()),
            address: form.address,
            server,
            port: form.port,
            password,
        },
    )
    .await?;

    Ok(redirect!(edit))
}

/// The test email arrived.
pub async fn update(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    email_accounts::confirm(&actor).await?;
    inertia::flash("toast", "Guests' emails come from your own address now.")?;

    Ok(redirect!(edit))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    email_accounts::remove(&actor).await?;
    inertia::flash("toast", "Guests' emails come from Tourkada's address again.")?;

    Ok(redirect!(edit))
}
