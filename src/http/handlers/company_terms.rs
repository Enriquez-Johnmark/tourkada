use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{self, atomically, audit};
use crate::models::{AuditAction, Company, FeeStep, PortalPolicy, User};
use crate::rules::FeeTable;
use crate::tenancy;

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct CompanyTermsForm {
    #[validate(max_length(20000))]
    booking_terms: Option<String>,
    #[validate(max_length(20000))]
    cancellation_policy: Option<String>,
    #[validate(max_length(20000))]
    waiver: Option<String>,
    #[validate(required, max_items(8), FeeTable)]
    cancellation_fees: Vec<FeeStep>,
}

pub async fn edit() -> laravel::Result<Page> {
    Ok(inertia::render(
        "settings/Terms",
        props! { "company" => tenancy::company().await? },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<CompanyTermsForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;

        if before.takes_online_bookings {
            if form.booking_terms.is_none() {
                invalid!(booking_terms => "Keep your booking terms while customers book on your site. They accept them before they book.");
            }

            if form.cancellation_policy.is_none() {
                invalid!(cancellation_policy => "Keep your cancellation policy while customers book on your site. They accept it before they book.");
            }
        }

        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Terms saved.")?;

    Ok(redirect!(edit))
}
