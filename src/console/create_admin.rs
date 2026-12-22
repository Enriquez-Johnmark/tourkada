use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;

use crate::actions::audit;
use crate::models::{AuditAction, Role, User};

const MINIMUM_PASSWORD_LENGTH: usize = 12;

/// Create an Admin account, such as the first one on a new server.
#[command("admin:create")]
async fn create_admin(console: &mut Console) -> laravel::Result<u8> {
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

    if User::query().filter(User::email.eq(&email)).exists().await? {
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

    db::transaction(async |_| {
        let user = create!(User {
            name: name.trim(),
            email: &email,
            email_verified_at: laravel::now(),
            password: &password,
            role: Role::Admin,
        })
        .await?;

        audit::created(None, AuditAction::StaffInvited, &user).await
    })
    .await?;

    console.success("Admin created. They can sign in now.");

    Ok(0)
}
