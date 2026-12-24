use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

use crate::http::handlers::public;
use crate::models::{PackageStatus, TourPackage};
use crate::tenancy;

/// Where an Admin gets a button for the company's other website. It is a plain link, so nothing of ours runs there.
pub async fn show() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let site = tenancy::company_url(&company.slug);
    let packages: Vec<Value> = TourPackage::trips()
        .filter(TourPackage::status.eq(PackageStatus::Published))
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?
        .iter()
        .map(|package| json!({ "title": package.title, "url": format!("{site}{}", public::tours::path(package)) }))
        .collect();

    Ok(inertia::render(
        "settings/BookingButton",
        props! { "url" => format!("{site}/"), "packages" => packages, "color" => company.brand_color },
    ))
}
