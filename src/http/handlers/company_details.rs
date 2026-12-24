use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{self, atomically, audit};
use crate::models::{AuditAction, Company, PortalPolicy, User};
use crate::tenancy;

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct CompanyDetailsForm {
    #[validate(required, max_length(150), label = "company name")]
    name: String,
    #[transform(lowercase)]
    #[validate(email, max_length(255))]
    contact_email: Option<String>,
    #[validate(max_length(50))]
    contact_phone: Option<String>,
    #[validate(max_length(500))]
    address: Option<String>,
    #[validate(max_length(100), label = "DOT accreditation number")]
    dot_accreditation: Option<String>,
    #[validate(max_length(100), label = "sender name")]
    email_sender_name: Option<String>,
}

pub async fn edit() -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "settings/Company",
        props! { "url" => tenancy::company_url(&company.slug), "company" => company },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<CompanyDetailsForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;

        if before.takes_online_bookings && form.contact_email.is_none() {
            invalid!(contact_email => "Keep an email address while customers book on your site. It's where we tell you about each booking.");
        }

        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Company details saved.")?;

    Ok(redirect!(edit))
}
