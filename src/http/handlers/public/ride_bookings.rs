use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::bookings::RideAddresses;
use crate::actions::online_bookings::{self, RideBooking};
use crate::actions::rides::{self, Calendar};
use crate::http::handlers::public::bookings::{self, BOOKED};
use crate::http::handlers::public::rides::{about, find, guests_of};
use crate::http::handlers::public::tours;
use crate::http::handlers::rides::company;
use crate::models::{Booking, Departure, Ride, van_rates};
use crate::rules::PhoneNumber;
use crate::time_zones;

/// How long the details of one ride fill in the way back, so the next person at a shared computer never sees them.
const WAY_BACK_MINUTES: i64 = 60;

#[laravel::query]
pub struct Choice {
    day: Option<Date>,
    #[default]
    time: String,
    guests: Option<i32>,
    /// A promo code to check. A link can carry one too.
    code: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct RideCheckoutForm {
    #[validate(max_length(100))]
    first_name: Option<String>,
    #[validate(required, max_length(100))]
    last_name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Enter an email address. We send your booking there."),
        email,
        max_length(255)
    )]
    email: String,
    #[validate(
        required.message("Enter a number we can call."),
        max_length(40),
        PhoneNumber
    )]
    contact_number: String,
    #[validate(max_length(40), PhoneNumber, label = "WhatsApp number")]
    whatsapp_number: Option<String>,
    #[validate(required.message("Say where we pick you up."), max_length(300), label = "pick-up")]
    pickup_address: String,
    #[validate(max_length(300), label = "drop-off")]
    dropoff_address: Option<String>,
    #[validate(max_length(20), label = "flight number")]
    flight_number: Option<String>,
    #[validate(max_length(1000), label = "request")]
    guest_request: Option<String>,
    #[validate(max_length(20), label = "affiliate code")]
    affiliate_code: Option<String>,
    #[validate(accepted.message("Read the terms and tick the box to book."))]
    accepts_terms: bool,
    #[validate(required)]
    offer: String,
    #[validate(required)]
    total_centavos: i64,
    #[serde(default)]
    wants_news: bool,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

/// The short form for a ride. Nothing is held yet.
pub async fn create(
    Params(slug): Params<String>,
    Query(choice): Query<Choice>,
    session: Session,
) -> laravel::Result<Page> {
    let company = company().await?;
    let ride = find(&slug).await?;
    let package = &ride.tour_package;
    let day = choice.day.or_abort(404)?;
    let guests = guests_of(&ride, choice.guests)?;
    let is_free = Calendar::of(&ride).await?.times(day, guests)?.contains(&choice.time);
    let held_until = if is_free {
        let pickup = time_zones::moment(&package.time_zone, day, &choice.time)?;
        let cutoff = pickup - i64::from(package.booking_cutoff_hours).hours();

        Some((laravel::now().timestamp() + 24.hours()).min(cutoff))
    } else {
        None
    };

    Ok(inertia::render(
        "public/RideCheckout",
        props! {
            "photo" => tours::photos_of([package.id]).await?.remove(&package.id).and_then(|photos| photos.into_iter().next()),
            "ride" => about(&ride),
            "day" => day,
            "time" => choice.time,
            "guests" => guests,
            "is_free" => is_free,
            "held_until" => held_until,
            "can_book" => company.takes_online_bookings,
            "offers_news" => company.sends_news,
            "known" => known(&session, &ride).await?,
            "code" => bookings::checked_code(choice.code.as_deref()).await?,
            "offer" => online_bookings::offer_of(&company, package, &van_rates(package.base_price_centavos)),
            "terms" => tours::terms(&company, package),
        },
    ))
}

pub async fn store(
    Params(slug): Params<String>,
    session: Session,
    Query(choice): Query<Choice>,
    input: ValidRequest<RideCheckoutForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    company().await?;
    let ride = find(&slug).await?;
    let day = choice.day.or_abort(404)?;
    let guests = guests_of(&ride, choice.guests)?;
    let from = bookings::refuse_programs(&request, form.website.as_deref()).await?;

    if ride.goes_to.is_some() && form.dropoff_address.is_none() {
        invalid!(dropoff_address => "Say where we drop you off.");
    }

    let news_for = form.wants_news.then(|| form.email.clone());
    let booking = online_bookings::create_on_ride(
        ride.tour_package_id,
        day,
        &choice.time,
        &from,
        RideBooking {
            guests,
            first_name: form.first_name,
            last_name: form.last_name,
            email: form.email,
            contact_number: form.contact_number,
            whatsapp_number: form.whatsapp_number,
            addresses: RideAddresses {
                pickup_address: Some(form.pickup_address),
                dropoff_address: form.dropoff_address,
                flight_number: form.flight_number,
            },
            guest_request: form.guest_request,
            affiliate_code: form.affiliate_code,
            offer: form.offer,
            total_centavos: form.total_centavos,
        },
    )
    .await?;

    bookings::thank(&session, &booking, news_for).await
}

/// What this visitor typed for the ride they just booked, turned around for the way back. Only their own session has it.
async fn known(session: &Session, ride: &Ride) -> laravel::Result<Option<Value>> {
    let Some(id) = session.get::<u64>(BOOKED) else {
        return Ok(None);
    };
    let since = laravel::now().timestamp() - WAY_BACK_MINUTES.minutes();
    let Some(booking) = Booking::query()
        .with((Booking::guests, Booking::departure))
        .filter(
            Booking::id.eq(id)
                & Booking::created_at.ge(since)
                & Booking::guest_details_deleted_at.is_null()
                & Booking::departure.exists_where(Departure::busy_from.is_not_null()),
        )
        .first()
        .await?
    else {
        return Ok(None);
    };
    let there = rides::of_package(booking.departure.tour_package_id).await?;

    if rides::way_back(&there, std::slice::from_ref(ride)).is_none() {
        return Ok(None);
    }

    Ok(booking.guests.iter().find(|guest| guest.is_lead).map(|lead| {
        json!({
            "first_name": lead.first_name,
            "last_name": lead.last_name,
            "email": lead.email,
            "contact_number": lead.contact_number,
            "whatsapp_number": lead.whatsapp_number,
            "pickup_address": booking.dropoff_address.as_deref(),
            "dropoff_address": booking.pickup_address.as_deref(),
        })
    }))
}
