use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::tenancy;

#[laravel::input]
#[validate(anyone)]
pub struct FindCompany {
    #[transform(lowercase)]
    #[validate(required, max_length(100), label = "company address")]
    company: String,
}

pub async fn show() -> Page {
    inertia::render("FrontDoor", props! { "domain" => tenancy::domain() })
}

pub async fn store(Valid(form): Valid<FindCompany>) -> laravel::Result<Response> {
    // People often paste the whole address...
    let label = form
        .company
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let label = label.split(['.', '/', ':']).next().unwrap_or_default();

    match tenancy::find_company(label).await? {
        Some(company) => {
            Ok(inertia::location(format!("{}/login", tenancy::company_url(&company.slug))).into_response())
        }
        None => invalid!(company => "No company uses that address. Check your invitation email for the right one."),
    }
}
