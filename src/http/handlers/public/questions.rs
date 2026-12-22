use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};

use crate::tenancy;

/// What customers often ask. There is no page until the company has answered something.
pub async fn index() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    laravel::abort_if(company.questions.is_empty(), 404)?;

    head::merge(
        Head::new()
            .title("Common questions")
            .description(format!(
                "What guests often ask {} before a trip, with answers.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render(
        "public/Questions",
        props! { "questions" => company.questions },
    ))
}
