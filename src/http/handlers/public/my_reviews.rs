use laravel::context;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::actions::audit;
use crate::actions::reviews::{self, Written};
use crate::connection;
use crate::models::{Booking, Departure};

#[laravel::input]
#[validate(anyone)]
pub struct MyReviewForm {
    #[validate(required, between(1, 5))]
    rating: i32,
    #[validate(required, max_length(60), label = "name")]
    author: String,
    #[validate(max_length(3000), label = "review")]
    body: Option<String>,
}

/// The page a guest opens from the email after their trip. Whoever has the link can write, so it shows nothing about
/// who was on the booking.
pub async fn show(Params((_, id)): Params<(String, u64)>, request: Request) -> laravel::Result<Page> {
    let booking = Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .filter(Booking::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;
    laravel::abort_unless(reviews::may_write(&booking)?, 404)?;
    let review = reviews::of_booking(id).await?;

    Ok(inertia::render(
        "public/WriteReview",
        props! {
            "action" => request.full_url(),
            "title" => &booking.departure.tour_package.title,
            "departs_on" => booking.departure.departs_on,
            "review" => review.map(|review| json!({
                "rating": review.rating,
                "author": review.author,
                "body": review.body,
                "is_hidden": review.hidden_because.is_some(),
            })),
        },
    ))
}

pub async fn store(
    Params((_, id)): Params<(String, u64)>,
    input: ValidRequest<MyReviewForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    limit(id, &request).await?;
    context::add_hidden(audit::CUSTOMER, true);
    let written = Written {
        rating: form.rating,
        author: form.author,
        body: form.body,
    };
    reviews::save(id, written).await?;
    inertia::flash("toast", "Thank you! Your review is saved.")?;

    Ok(Redirect::to(request.full_url()))
}

pub async fn destroy(Params((_, id)): Params<(String, u64)>, request: Request) -> laravel::Result<Redirect> {
    limit(id, &request).await?;
    context::add_hidden(audit::CUSTOMER, true);
    reviews::withdraw(None, id).await?;
    inertia::flash("toast", "Your review is deleted.")?;

    Ok(Redirect::to(request.full_url()))
}

/// A new review emails the office, and deleting it allows another one.
async fn limit(booking_id: u64, request: &Request) -> laravel::Result<()> {
    for key in [
        format!("reviews:{booking_id}"),
        format!("reviews:{}", connection::of(request)),
    ] {
        if rate_limit::attempt(&key, Limit::per(10, 1.hour())).await?.is_err() {
            invalid!(status => "You changed your review several times. Wait a while, then try again.");
        }
    }

    Ok(())
}
