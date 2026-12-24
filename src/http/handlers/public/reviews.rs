use laravel::head::{self, Head, OgType, Robots};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions;
use crate::models::{PackageStatus, Review, TourPackage};
use crate::tenancy;

/// How many reviews a page about something else shows.
const NEWEST: u64 = 3;

#[laravel::query]
pub struct ReviewFilters {
    /// The last part of a trip's address.
    trip: Option<String>,
}

pub async fn index(Query(filters): Query<ReviewFilters>) -> laravel::Result<Page> {
    let package = match &filters.trip {
        Some(slug) => Some(
            TourPackage::trips()
                .filter(TourPackage::slug.eq(slug.as_str()) & TourPackage::status.eq(PackageStatus::Published))
                .first()
                .await?
                .or_abort(404)?,
        ),
        None => None,
    };
    let by_package = actions::reviews::ratings().await?;
    let ratings = match &package {
        Some(package) => by_package.get(&package.id).copied().unwrap_or_default(),
        None => actions::reviews::sum(by_package.values()),
    };
    let mut query = Review::query().with(Review::tour_package).filter(Review::is_shown());

    if let Some(package) = &package {
        query = query.filter(Review::tour_package_id.eq(package.id));
    }

    let reviews = query
        .order_by(Review::id.desc())
        .paginate(12)
        .await?
        .with_query_string()
        .map(|review| in_list(&review));
    let company = tenancy::company().await?;
    let mut about = Head::new()
        .title("Reviews from our guests")
        .description(format!(
            "What guests of {} say about their trips. Only people who travelled can write a review.",
            company.name
        ))
        .og_type(OgType::Website)
        .paginated(&reviews);

    // The full list has these too, so a search needs only that one...
    if package.is_some() {
        about = about.robots([Robots::NoIndex, Robots::Follow]);
    }

    head::merge(about);

    Ok(inertia::render(
        "public/Reviews",
        props! {
            "reviews" => reviews,
            "ratings" => ratings,
            "score" => actions::reviews::score(&ratings)?,
            "trip" => package.map(|package| json!({ "slug": package.slug, "title": package.title })),
        },
    ))
}

/// The newest reviews, of these packages or of all. They are never chosen by their rating.
pub async fn newest(package_ids: Option<&[u64]>) -> laravel::Result<Vec<Value>> {
    let mut query = Review::query()
        .with(Review::tour_package)
        .filter(Review::is_shown() & Review::body.is_not_null());

    if let Some(ids) = package_ids {
        query = query.filter(Review::tour_package_id.is_in(ids.iter().copied()));
    }

    Ok(query
        .order_by(Review::id.desc())
        .limit(NEWEST)
        .get()
        .await?
        .iter()
        .map(in_list)
        .collect())
}

/// Needs the package. Leaves out the booking and the exact day, which could say who the guest is.
fn in_list(review: &Review) -> Value {
    let package = &review.tour_package;

    json!({
        "id": review.id,
        "rating": review.rating,
        "author": review.author,
        "body": review.body,
        "reply": review.reply,
        "travelled_in": review.travelled_on.first_of_month(),
        "trip": {
            "title": package.title,
            "slug": (package.status == PackageStatus::Published).then_some(&package.slug),
        },
    })
}
