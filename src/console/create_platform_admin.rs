use laravel::console::{Console, command};
use laravel::model::create;

use crate::actions::audit;
use crate::models::{AuditAction, Role, User};
use crate::tenancy::{self, Tenant};

const MINIMUM_PASSWORD_LENGTH: usize = 12;

/// Create an account for someone who runs Tourkada, such as the first one on a new server.
#[command("platform:admin")]
async fn create_platform_admin(console: &mut Console) -> laravel::Result<u8> {
    let name = console.ask("What is their name?").required(true).await?;
    let email = console
        .ask("What is their email address?")
        .required(true)
        .validate(|email: &String| match email.contains('@') {
            true => Ok(()),
            false => Err("Enter an email address."),
        })
        .await?
        .trim()
        .to_lowercase();

    let taken = tenancy::within(Tenant::Platform, async || {
        User::query().filter(User::email.eq(&email)).exists().await
    })
    .await?;

    if taken {
        console.error("Someone already uses that email address.");

        return Ok(1);
    }

    let password = console
        .password("Choose a password (at least 12 characters)")
        .required(true)
        .validate(
            |password: &String| match password.chars().count() >= MINIMUM_PASSWORD_LENGTH {
                true => Ok(()),
                false => Err("Use at least 12 characters."),
            },
        )
        .await?;

    tenancy::within(Tenant::Platform, async || {
        let user = create!(User {
            name: name.trim(),
            email: &email,
            email_verified_at: laravel::now(),
            password: &password,
            role: Role::PlatformAdmin,
        })
        .await?;

        audit::created(None, AuditAction::StaffInvited, &user).await
    })
    .await?;

    console.success("Account created. They can sign in at the admin address.");

    Ok(0)
}
