use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::demonstrations;
use crate::connection;
use crate::models::DemonstrationRequest;
use crate::rules::PhoneNumber;

#[laravel::input(fills = DemonstrationRequest)]
#[validate(anyone)]
pub struct DemonstrationForm {
    #[validate(required, max_length(100), label = "name")]
    name: String,
    #[validate(required, max_length(150), label = "company name")]
    company: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), label = "email address")]
    email: String,
    #[validate(max_length(40), PhoneNumber, label = "phone number")]
    phone: Option<String>,
    #[validate(max_length(2_000), label = "message")]
    message: Option<String>,
    /// Hidden from people, so only a program fills it in.
    #[fill(skip)]
    website: Option<String>,
}

/// Tourkada's own website, for tour companies.
pub async fn show() -> Page {
    head::merge(
        Head::new()
            .title("Tourkada: booking software for tour operators in the Philippines")
            .description(
                "Your booking site, your agents and your office sell the same seats. Packages, departures, bookings \
                 and check-in for tour operators in the Philippines.",
            )
            .canonical()
            .og_type(OgType::Website),
    );

    inertia::render("Welcome", props! {})
}

pub async fn store(input: ValidRequest<DemonstrationForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    if form.website.is_some() {
        invalid!(email => "We couldn't take this address. Try another one.");
    }

    // Each one ends in an email to the whole team...
    let key = format!("demonstration:{}", connection::of(&request));

    if rate_limit::attempt(&key, Limit::per(5, 24.hours())).await?.is_err() {
        invalid!(email => "We have your requests already. We'll write to you.");
    }

    demonstrations::ask(form).await?;

    Ok(redirect!(show))
}
