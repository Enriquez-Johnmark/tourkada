use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::company_details;
use crate::models::{AuditAction, PortalPolicy, User};
use crate::{pictures, tenancy};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct LogoForm {
    #[validate(required, mimes("jpg", "png", "webp"), max_kilobytes(5120))]
    logo: UploadedFile,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<LogoForm>,
) -> laravel::Result<Redirect> {
    let Some(logo) = pictures::store_logo(&form.logo).await? else {
        invalid!(logo => pictures::UNREADABLE);
    };
    replace(&actor, Some(logo)).await?;
    inertia::flash("toast", "Logo saved.")?;

    Ok(redirect!(company_details::edit))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    replace(&actor, None).await?;
    inertia::flash("toast", "Logo removed.")?;

    Ok(redirect!(company_details::edit))
}

async fn replace(actor: &User, logo: Option<String>) -> laravel::Result<()> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { logo: logo.clone() }).await?;
        pictures::delete(before.logo.clone().into_iter().collect()).await?;

        audit::updated(actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await
}
