use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::{self, atomically, audit};
use crate::models::{AuditAction, Company, PortalPolicy, Question, User};
use crate::tenancy;

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct SitePagesForm {
    #[validate(max_length(20_000), label = "text")]
    about: Option<String>,
    #[validate(max_length(20_000), label = "text")]
    impact: Option<String>,
    #[serde(default)]
    #[validate(max_items(30))]
    questions: Vec<Question>,
}

/// The pages of the booking site that the company writes itself.
pub async fn edit() -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "settings/SitePages",
        props! {
            "about" => company.about,
            "impact" => company.impact,
            "photo" => company.about_photo,
            "questions" => company.questions,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<SitePagesForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Pages saved.")?;

    Ok(redirect!(edit))
}
