use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::guest_details;
use crate::models::{AuditAction, Company, PortalPolicy, User};
use crate::tenancy;

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct GuestDetailsPeriodForm {
    #[validate(min_value(12), max_value(120), label = "time")]
    guest_details_months: Option<i32>,
}

/// How long the company keeps guests' details after their trip.
pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<GuestDetailsPeriodForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Saved.")?;

    Ok(redirect!(guest_details::show))
}
