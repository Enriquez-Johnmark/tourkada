use laravel::context;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::actions::online_bookings::MAX_GUESTS;
use crate::actions::{audit, seats, waiting_list};
use crate::connection;
use crate::http::handlers::public::tours;
use crate::models::{Departure, DepartureStatus, PackageStatus};
use crate::tenancy;

#[laravel::input]
#[validate(anyone)]
pub struct WaitingListForm {
    #[validate(required, email, max_length(255), label = "email address")]
    email: String,
    #[validate(required, between(1, 10), label = "number of guests")]
    guests: i32,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

pub async fn create(mut departure: Departure) -> laravel::Result<Page> {
    refuse_hidden(&mut departure).await?;
    let left = i64::from(departure.capacity) - seats::taken_on(&departure).await?.total();
    let package = &departure.tour_package;

    Ok(inertia::render(
        "public/WaitingList",
        props! {
            "tour" => json!({ "slug": package.slug, "title": package.title }),
            "date" => tours::date(&departure, left)?,
            "max_guests" => MAX_GUESTS.min(usize::try_from(departure.capacity)?),
        },
    ))
}

pub async fn store(mut departure: Departure, input: ValidRequest<WaitingListForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    refuse_hidden(&mut departure).await?;

    if form.website.is_some() {
        invalid!(email => "We couldn't take this address. Call us and we'll help.");
    }

    limit(&request, &form.email).await?;
    context::add_hidden(audit::CUSTOMER, true);
    waiting_list::join(departure.id, &form.email, form.guests).await?;

    Ok(redirect!(create, &departure))
}

/// Each entry ends in an email, so nobody may fill a stranger's inbox through us. Lists of full dates and of trips
/// without a date count together.
pub async fn limit(request: &Request, email: &str) -> laravel::Result<()> {
    for (key, limit) in [
        (
            format!("waiting-list:{}", connection::of(request)),
            Limit::per(10, 1.hour()),
        ),
        (
            format!("waiting-list:{}:{}", tenancy::company().await?.id, email.to_lowercase()),
            Limit::per(10, 24.hours()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(email => "You asked for a lot of dates already. Contact us, and we'll help you find one.");
        }
    }

    Ok(())
}

/// What the site doesn't show has no list either.
async fn refuse_hidden(departure: &mut Departure) -> laravel::Result<()> {
    departure.load(Departure::tour_package).await?;
    let is_shown = !departure.is_private
        && departure.status != DepartureStatus::Draft
        && departure.tour_package.status == PackageStatus::Published;

    laravel::abort_unless(is_shown && tenancy::company().await?.takes_online_bookings, 404)
}
