use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::tenancy;

/// What the company does for the places it goes to. There is no page until it has written something.
pub async fn show() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let text = company.impact.or_abort(404)?;
    head::merge(
        Head::new()
            .title("Our impact")
            .description(format!(
                "What {} does for the places it goes to and the people who live there.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render("public/Impact", props! { "text" => text }))
}
