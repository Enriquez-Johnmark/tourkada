use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::place_texts;
use crate::models::{AuditAction, Company, PortalPolicy, TripReach, User};
use crate::tenancy;

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct TripReachForm {
    #[validate(required.message("Choose where you run trips."))]
    trip_reach: TripReach,
}

/// Only what the site shows changes. Places, countries and texts all stay, for when the company chooses again.
pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<TripReachForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Saved. Your site follows it from now on.")?;

    Ok(redirect!(place_texts::index))
}
