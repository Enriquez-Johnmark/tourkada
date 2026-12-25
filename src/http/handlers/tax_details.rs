use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::{self, atomically, audit};
use crate::models::{AuditAction, PortalPolicy, User};
use crate::rules::{self, TaxNumber};
use crate::{philippine_time, tenancy};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct TaxDetailsForm {
    #[validate(required, max_length(200), label = "registered name")]
    tax_name: String,
    #[validate(required, TaxNumber, label = "TIN")]
    tax_number: String,
    #[validate(required, max_length(500), label = "registered address")]
    tax_address: String,
    #[validate(required.message("Choose one. Your BIR certificate says which."))]
    is_vat_registered: Option<bool>,
    #[serde(default)]
    gives_receipts: bool,
    #[serde(default)]
    keeps_invoices: bool,
}

/// The company as the BIR knows it, and what Tourkada does with that.
pub async fn edit() -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "settings/Tax",
        props! {
            "certificate" => &company.bir_certificate,
            "invoices_since" => company.invoices_since,
            "details" => json!({
                "tax_name": company.tax_name,
                "tax_number": company.tax_number,
                "tax_address": company.tax_address,
                "is_vat_registered": company.is_vat_registered,
                "gives_receipts": company.gives_receipts,
                "keeps_invoices": company.invoices_since.is_some(),
            }),
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<TaxDetailsForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        let since = match before.invoices_since {
            _ if !form.keeps_invoices => None,
            Some(day) => Some(day),
            None => Some(philippine_time::today()?),
        };
        update!(company {
            tax_name: form.tax_name.as_str(),
            tax_number: rules::tax_number(&form.tax_number),
            tax_address: form.tax_address.as_str(),
            is_vat_registered: form.is_vat_registered,
            gives_receipts: form.gives_receipts,
            invoices_since: since,
        })
        .await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Tax details saved.")?;

    Ok(redirect!(edit))
}
