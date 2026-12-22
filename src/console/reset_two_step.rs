use laravel::console::{Console, command};
use laravel::model::update;
use serde_json::json;

use crate::actions::{audit, two_step};
use crate::models::{AuditAction, User};
use crate::tenancy::{self, Tenant};

/// Let someone on the Tourkada team sign in with only a password, when nobody else on the team can reset it.
#[command("platform:reset-two-step")]
async fn reset_two_step(console: &mut Console) -> laravel::Result<u8> {
    let email = console
        .ask("What is their email address?")
        .required(true)
        .await?
        .trim()
        .to_lowercase();

    let found = tenancy::within(Tenant::Platform, async || {
        let Some(mut user) = User::query().filter(User::email.eq(&email)).first().await? else {
            return Ok(false);
        };
        two_step::clear(&mut user).await?;
        update!(user { access_version += 1 }).await?;
        audit::changed(None, AuditAction::StaffTwoStepReset, &user, None, json!({})).await?;

        Ok(true)
    })
    .await?;

    if !found {
        console.error("Nobody on the Tourkada team uses that email address.");

        return Ok(1);
    }

    console.success("Done. They set it up again when they next sign in.");

    Ok(0)
}
