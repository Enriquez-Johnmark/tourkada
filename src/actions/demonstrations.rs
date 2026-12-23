use laravel::mail;
use laravel::model::{Fill, create};
use laravel::time::ToSpan;

use crate::mail::StaffAlert;
use crate::models::{DemonstrationRequest, Role, User};
use crate::tenancy::{self, Tenant};

/// The page promises that the details are gone after this many days.
pub const KEPT_DAYS: i64 = 180;

/// Keep the request and tell everyone on the Tourkada team. The email leaves out who asked, because it can be forwarded.
pub async fn ask(details: impl Fill<DemonstrationRequest>) -> laravel::Result<()> {
    tenancy::within(Tenant::Platform, async || {
        create!(DemonstrationRequest { ..details }).await?;
        let team = User::query()
            .filter(User::role.eq(Role::PlatformAdmin) & User::suspended_at.is_null())
            .filter(User::email_verified_at.is_not_null())
            .get()
            .await?;

        for member in &team {
            let alert = StaffAlert::for_team(
                "A tour company asks for a demonstration",
                "Answer within a day or two, while they still remember asking.",
                &[("See who asks".to_owned(), "/demonstrations".to_owned())],
            );
            mail::to(member).queue(alert).await?;
        }

        Ok(())
    })
    .await
}

/// Delete the requests that are older than we promised to keep them.
pub async fn forget_old() -> laravel::Result<()> {
    let oldest = laravel::now().timestamp() - (KEPT_DAYS * 24).hours();

    tenancy::within(Tenant::Platform, async || {
        DemonstrationRequest::query()
            .filter(DemonstrationRequest::created_at.lt(oldest))
            .delete()
            .await?;

        Ok(())
    })
    .await
}
