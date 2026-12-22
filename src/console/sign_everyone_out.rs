use laravel::auth::RememberToken;
use laravel::console::{Console, command};
use laravel::db;
use laravel::model::update;
use serde_json::json;

use crate::actions::audit;
use crate::models::{AuditAction, Company, User};
use crate::tenancy::{self, Tenant};

/// End every session at once, for when someone may have stolen one. `docs/data-breach-plan.md` says when.
#[command("platform:sign-everyone-out")]
async fn sign_everyone_out(console: &mut Console) -> laravel::Result<u8> {
    let is_sure = console
        .confirm("Sign out all staff and customers, at every company?")
        .default(false)
        .await?;

    if !is_sure {
        return Ok(1);
    }

    db::transaction(async |_| {
        let companies = tenancy::within(Tenant::Platform, async || {
            end_sessions().await?;

            Company::query().order_by(Company::id.asc()).get().await
        })
        .await?;

        for company in &companies {
            tenancy::within(Tenant::Company(company.id), async || {
                end_sessions().await?;

                audit::changed(None, AuditAction::StaffSignedOut, company, None, json!({})).await
            })
            .await?;
        }

        // Customers have no account, only a session...
        db::query!("DELETE FROM sessions").delete().await?;

        Ok(())
    })
    .await?;

    console.success("Done. Everyone has to sign in again. Invitations that nobody accepted yet must be sent again.");

    Ok(0)
}

async fn end_sessions() -> laravel::Result<()> {
    update!(User::query() {
        access_version += 1,
        remember_token: None::<RememberToken>,
    })
    .await?;

    Ok(())
}
