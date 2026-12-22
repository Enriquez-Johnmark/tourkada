use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::url;
use serde_json::json;

use crate::actions::{audit, data_exports};
use crate::http::handlers::two_step::PasswordForm;
use crate::models::{AuditAction, User};
use crate::philippine_time;
use crate::tenancy;

const LINK_MINUTES: i64 = 30;

pub async fn show() -> Page {
    inertia::render("settings/Export", props! { "minutes" => LINK_MINUTES })
}

/// Record who asked, and give them a link that soon stops working.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(_): Valid<PasswordForm>,
) -> laravel::Result<Redirect> {
    let company = tenancy::company().await?;
    let link = url::temporary_signed_route(download, LINK_MINUTES.minutes(), &company.slug)?;

    audit::changed(
        Some(&actor),
        AuditAction::CompanyDataExported,
        &company,
        None,
        json!({}),
    )
    .await?;
    inertia::flash("download_url", link)?;

    Ok(redirect!(show))
}

pub async fn download() -> laravel::Result<Download> {
    let company = tenancy::company().await?;
    let name = format!("{}-{}.zip", company.slug, philippine_time::today()?);

    Ok(Download::new(name, data_exports::zip().await?))
}
