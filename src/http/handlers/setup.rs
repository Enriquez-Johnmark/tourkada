use laravel::inertia::{self, Page, props};

use crate::actions::payments;
use crate::models::{PackageStatus, SetupStep, TourPackage};
use crate::tenancy;

pub async fn show() -> laravel::Result<Page> {
    Ok(inertia::render("Setup", props! { "missing" => missing_steps().await? }))
}

pub async fn missing_steps() -> laravel::Result<Vec<SetupStep>> {
    let has_published_package = TourPackage::trips()
        .filter(TourPackage::status.eq(PackageStatus::Published))
        .exists()
        .await?;

    Ok(tenancy::company()
        .await?
        .missing_setup(has_published_package, payments::takes().await?))
}
