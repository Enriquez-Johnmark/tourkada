use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::{boats, online_bookings, pickups};
use crate::http::handlers::public::boats::{company, find};
use crate::http::handlers::public::bookings::{self, CheckoutForm};
use crate::http::handlers::public::tours;
use crate::models::{BoatTrip, Vehicle};
use crate::{countries, time_zones};

#[laravel::query]
pub struct Choice {
    /// The address of the trip.
    #[default]
    trip: String,
    day: Option<Date>,
    guests: Option<i32>,
    /// A promo code to check. A link can carry one too.
    code: Option<String>,
}

impl Choice {
    fn trip_of<'boat>(&self, boat: &'boat Vehicle) -> laravel::Result<&'boat BoatTrip> {
        boats::trips_on_offer(boat)
            .into_iter()
            .find(|trip| trip.tour_package.slug == self.trip)
            .or_abort(404)
    }
}

/// The form for booking a whole boat. Nothing is held yet.
pub async fn create(Params(slug): Params<String>, Query(choice): Query<Choice>) -> laravel::Result<Page> {
    let company = company().await?;
    let boat = find(&slug).await?;
    let trip = choice.trip_of(&boat)?;
    let package = &trip.tour_package;
    let day = choice.day.or_abort(404)?;
    let time = package.departure_time.as_deref().or_abort(404)?;
    let leaves = time_zones::moment(&package.time_zone, day, time)?;
    let cutoff = leaves - i64::from(package.booking_cutoff_hours).hours();
    let most = boat.guests_on(package).or_abort(404)?;
    let is_free = boats::free_days(boat.id, package).await?.contains(&day);
    let countries = countries::codes();

    Ok(inertia::render(
        "public/Checkout",
        props! {
            "photo" => boat.boat_photos.iter().min_by_key(|photo| (photo.position, photo.id)),
            "tour" => json!({ "slug": package.slug, "title": package.title, "meeting_point": package.meeting_point }),
            "boat" => json!({ "slug": boat.slug, "name": boat.name, "included_guests": trip.included_guests }),
            "date" => json!({
                "id": 0,
                "departs_on": day,
                "last_day": package.last_day_from(day),
                "departure_time": time,
                "time_zone": package.time_zone,
                "price_centavos": trip.price_centavos,
                "seats_left": most,
                "availability": if is_free { tours::Availability::Open } else { tours::Availability::Closed },
                "opens_on": null,
            }),
            "guests" => choice.guests.unwrap_or(1).clamp(1, most),
            "can_book" => company.takes_online_bookings,
            "offers_news" => company.sends_news,
            "held_until" => (laravel::now().timestamp() + 24.hours()).min(cutoff),
            "max_guests" => most,
            "is_private" => false,
            "rates" => trip.rates(),
            "extras" => &package.extras,
            "local_fees" => &package.local_fees,
            "pickups" => pickups::offered_at(package, leaves)?,
            "code" => bookings::checked_code(choice.code.as_deref()).await?,
            "offer" => online_bookings::offer_of(&company, package, &trip.rates()),
            "terms" => tours::terms(&company, package),
            "countries" => countries,
        },
    ))
}

pub async fn store(
    Params(slug): Params<String>,
    session: Session,
    Query(choice): Query<Choice>,
    input: ValidRequest<CheckoutForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    company().await?;
    let boat = find(&slug).await?;
    let trip = choice.trip_of(&boat)?;
    let day = choice.day.or_abort(404)?;
    let most = usize::try_from(boat.guests_on(&trip.tour_package).or_abort(404)?)?;
    let from = bookings::check(&request, &form, most).await?;
    let news_for = form.news_for();
    let booking =
        online_bookings::create_on_boat(boat.id, trip.tour_package_id, day, &from, form.into_booking()).await?;

    bookings::thank(&session, &booking, news_for).await
}
