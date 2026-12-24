use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{self, atomically, audit};
use crate::models::{AuditAction, Company, PortalPolicy, User};
use crate::tenancy;

/// What customers can do on the booking site.
#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct SiteFeaturesForm {
    #[serde(default)]
    takes_online_bookings: bool,
    #[serde(default)]
    asks_for_reviews: bool,
    #[serde(default)]
    takes_private_trips: bool,
    #[serde(default)]
    rents_boats: bool,
    #[serde(default)]
    rents_vans: bool,
    #[serde(default)]
    sells_gift_vouchers: bool,
    #[serde(default)]
    sends_news: bool,
}

/// Customers accept the terms before they book, and the office hears about each booking by email.
fn missing_for_bookings(company: &Company) -> Vec<&'static str> {
    [
        ("an email address for customers", company.contact_email.is_some()),
        ("your booking terms", company.booking_terms.is_some()),
        ("your cancellation policy", company.cancellation_policy.is_some()),
    ]
    .into_iter()
    .filter_map(|(detail, is_there)| (!is_there).then_some(detail))
    .collect()
}

pub async fn edit() -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "settings/SiteFeatures",
        props! {
            "url" => tenancy::company_url(&company.slug),
            "missing" => missing_for_bookings(&company),
            "takes_payments" => actions::payments::takes().await?,
            "features" => json!({
                "takes_online_bookings": company.takes_online_bookings,
                "asks_for_reviews": company.asks_for_reviews,
                "takes_private_trips": company.takes_private_trips,
                "rents_boats": company.rents_boats,
                "rents_vans": company.rents_vans,
                "sells_gift_vouchers": company.sells_gift_vouchers,
                "sends_news": company.sends_news,
            }),
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<SiteFeaturesForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let missing = missing_for_bookings(&before);

        if form.takes_online_bookings && !missing.is_empty() {
            invalid!(takes_online_bookings => format!("Before customers can book, add {}.", missing.join(", ")));
        }

        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Saved. Your site shows it now.")?;

    Ok(redirect!(edit))
}
