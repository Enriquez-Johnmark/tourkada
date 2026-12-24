use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::public::{places, tours};
use crate::models::{AuditAction, Company, PortalPolicy, Theme, User};
use crate::rules::ReadableColor;
use crate::{philippine_time, tenancy};

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct SiteLookForm {
    #[validate(required)]
    theme: Theme,
    #[transform(lowercase)]
    #[validate(required, ReadableColor, label = "color")]
    brand_color: String,
}

/// How the booking site looks, with everything needed to show it before it is saved.
pub async fn edit() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let places = places::to_choose_from(company.reach()).await?;

    Ok(inertia::render(
        "settings/SiteLook",
        props! {
            "theme" => company.theme,
            "first_page" => company.first_page(),
            "color" => company.brand_color,
            "tours" => tours::bookable().await?,
            "places" => places,
            "today" => philippine_time::today()?,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<SiteLookForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Your site has its new look.")?;

    Ok(redirect!(edit))
}
