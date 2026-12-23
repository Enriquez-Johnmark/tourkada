use laravel::context;
use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::{audit, news};
use crate::connection;
use crate::tenancy;

#[laravel::input]
#[validate(anyone)]
pub struct NewsForm {
    #[validate(required, email, max_length(255), label = "email address")]
    email: String,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

/// Where someone asks for the company's news.
pub async fn create() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    laravel::abort_unless(company.sends_news, 404)?;
    head::merge(
        Head::new()
            .title("News by email")
            .description(format!(
                "New trips and offers of {}, by email. One press stops them.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render("public/News", props! {}))
}

pub async fn store(input: ValidRequest<NewsForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let company = tenancy::company().await?;
    laravel::abort_unless(company.sends_news, 404)?;

    if form.website.is_some() {
        invalid!(email => "We couldn't take this address. Call us and we'll help.");
    }

    // Each one ends in an email, so nobody may fill a stranger's inbox through us...
    for (key, limit) in [
        (format!("news:{}", connection::of(&request)), Limit::per(10, 1.hour())),
        (
            format!("news:{}:{}", company.id, form.email.to_lowercase()),
            Limit::per(3, 24.hours()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(email => "We wrote to this address already. Look in its inbox, or try again tomorrow.");
        }
    }

    context::add_hidden(audit::CUSTOMER, true);
    news::ask(&form.email).await?;

    Ok(redirect!(create))
}
