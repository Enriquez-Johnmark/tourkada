use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::conversations::NewConversation;
use crate::http::handlers::public::conversations;
use crate::mail::long_day;
use crate::models::{PackageStatus, TourPackage, TripRequest};
use crate::rules::PhoneNumber;
use crate::{philippine_time, tenancy};

#[laravel::query]
pub struct TripQuery {
    /// The address of a trip, which the form then starts with.
    #[default]
    trip: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct PrivateTripForm {
    tour_package_id: Option<u64>,
    day: Option<Date>,
    #[validate(required, between(1, 1000), label = "number of guests")]
    guests: i32,
    #[validate(required, max_length(150))]
    name: String,
    #[validate(required, email, max_length(255), label = "email address")]
    email: String,
    #[validate(max_length(40), PhoneNumber, label = "phone number")]
    phone: Option<String>,
    #[validate(max_length(4000), label = "message")]
    text: Option<String>,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

pub async fn create(Query(query): Query<TripQuery>) -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    laravel::abort_unless(company.takes_private_trips, 404)?;
    head::merge(
        Head::new()
            .title("Private trips")
            .description(format!(
                "Ask {} for a trip in the Philippines for only your group, on a date you choose.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );
    let tours = offered().await?;

    Ok(inertia::render(
        "public/PrivateTrip",
        props! {
            "chosen" => tours.iter().find(|tour| tour.slug == query.trip).map(|tour| tour.id),
            "tours" => tours.iter().map(|tour| json!({ "id": tour.id, "title": tour.title })).collect::<Vec<Value>>(),
            "today" => philippine_time::today()?,
        },
    ))
}

/// A request is a conversation, so the office hears about it at once and answers in Messages.
pub async fn store(session: Session, input: ValidRequest<PrivateTripForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    laravel::abort_unless(tenancy::company().await?.takes_private_trips, 404)?;

    if form.website.is_some() {
        invalid!(text => "We couldn't take this message. Call us and we'll help.");
    }

    if form
        .day
        .is_some_and(|day| day < philippine_time::today().unwrap_or(day))
    {
        invalid!(day => "Choose a day that hasn't passed.");
    }

    let tour = match form.tour_package_id {
        Some(id) => {
            let Some(tour) = offered().await?.into_iter().find(|tour| tour.id == id) else {
                invalid!(tour_package_id => "This trip isn't offered any more. Choose another one.");
            };

            Some(tour)
        }
        None => None,
    };
    let title = tour.as_ref().map_or("something else", |tour| tour.title.as_str());
    let guests = format!("{} guest{}", form.guests, if form.guests == 1 { "" } else { "s" });
    let mut text = format!(
        "Trip: {title}\nDay: {}\nGroup: {guests}",
        form.day.map_or_else(|| "not sure yet".to_owned(), long_day)
    );

    if let Some(phone) = &form.phone {
        text += &format!("\nPhone: {phone}");
    }

    if let Some(words) = &form.text {
        text += &format!("\n\n{words}");
    }

    let subject: String = format!("Private trip for {guests}: {title}")
        .chars()
        .take(150)
        .collect();

    conversations::start(
        &session,
        &request,
        NewConversation {
            name: form.name,
            email: form.email,
            subject,
            booking_reference: None,
            trip_request: Some(TripRequest {
                tour_package_id: tour.map(|tour| tour.id),
                day: form.day,
                guests: form.guests,
            }),
            text,
        },
    )
    .await
}

async fn offered() -> laravel::Result<Vec<TourPackage>> {
    TourPackage::trips()
        .filter(TourPackage::status.eq(PackageStatus::Published))
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await
}
