use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::tenancy;

/// The company's papers, which a business that sells online must show (D-161). There is no page without the picture.
pub async fn show() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let certificate = company.bir_certificate.or_abort(404)?;
    head::merge(
        Head::new()
            .title("Our registration")
            .description(format!("How {} is registered with the government.", company.name))
            .canonical(),
    );

    Ok(inertia::render(
        "public/Registration",
        props! {
            "certificate" => certificate,
            "tax_name" => company.tax_name,
            "accreditation" => company.dot_accreditation,
        },
    ))
}
