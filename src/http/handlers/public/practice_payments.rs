use laravel::inertia::{self, HttpResponse, Page, props};
use laravel::prelude::*;

use crate::gateways::practice;

#[laravel::input]
#[validate(anyone)]
pub struct PracticeForm {
    #[serde(default)]
    pays: bool,
}

/// The page of a provider that only pretends. It never exists on the live server.
pub async fn show(Params(reference): Params<String>) -> laravel::Result<Page> {
    let practice = practice::find(&reference).await?.or_abort(404)?;

    Ok(inertia::render(
        "public/PracticePayment",
        props! {
            "reference" => reference,
            "title" => practice.title,
            "amount_centavos" => practice.amount_centavos,
        },
    ))
}

pub async fn store(
    Params(reference): Params<String>,
    Valid(form): Valid<PracticeForm>,
) -> laravel::Result<HttpResponse> {
    let mut practice = practice::find(&reference).await?.or_abort(404)?;

    if form.pays {
        practice.is_paid = true;
        practice::save(&reference, &practice).await?;
    }

    inertia::location(practice.return_url)
}
