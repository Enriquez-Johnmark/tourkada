use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::actions;
use crate::models::{PortalPolicy, Review, User};
use crate::tenancy;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Show {
    #[default]
    All,
    /// On the site without a reply.
    Unanswered,
    Hidden,
}

#[laravel::query]
pub struct ReviewFilters {
    #[default]
    show: Show,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ReplyForm {
    /// Empty removes the reply.
    #[validate(max_length(2000))]
    reply: Option<String>,
}

/// What guests wrote, newest first.
pub async fn index(Query(filters): Query<ReviewFilters>) -> laravel::Result<Page> {
    let query = Review::query().with((Review::booking, Review::tour_package));
    let query = match filters.show {
        Show::All => query,
        Show::Unanswered => query.filter(Review::is_shown() & Review::reply.is_null()),
        Show::Hidden => query.filter(Review::hidden_because.is_not_null()),
    };
    let reviews = query
        .order_by(Review::id.desc())
        .paginate(20)
        .await?
        .with_query_string()
        .map(|review| {
            json!({
                "id": review.id,
                "rating": review.rating,
                "author": review.author,
                "body": review.body,
                "reply": review.reply,
                "replied_at": review.replied_at,
                "hidden_because": review.hidden_because,
                "created_at": review.created_at,
                "travelled_on": review.travelled_on,
                "trip": review.tour_package.title,
                "booking": { "id": review.booking_id, "reference": review.booking.reference },
            })
        });
    let ratings = actions::reviews::ratings().await?;

    Ok(inertia::render(
        "reviews/Index",
        props! {
            "reviews" => reviews,
            "show" => filters.show,
            "score" => actions::reviews::score(&actions::reviews::sum(ratings.values()))?,
            "is_asking" => tenancy::company().await?.asks_for_reviews,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    review: Review,
    Valid(form): Valid<ReplyForm>,
) -> laravel::Result<Redirect> {
    let is_reply = form.reply.is_some();
    actions::reviews::reply(&actor, review.id, form.reply).await?;
    inertia::flash(
        "toast",
        if is_reply {
            "Your reply is on the site."
        } else {
            "Reply removed."
        },
    )?;

    Ok(Redirect::back())
}
