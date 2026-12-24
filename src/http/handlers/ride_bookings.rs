use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::actions::bookings::{self, NewBooking};
use crate::actions::{atomically, rides};
use crate::http::handlers::bookings::{SeatStatus, show};
use crate::http::handlers::rides::company;
use crate::models::{BookingSource, PortalPolicy, Ride, User};
use crate::philippine_time;
use crate::rules::PhoneNumber;

/// A ride for someone who calls, on one page.
#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct RideBookingForm {
    #[validate(required, exists(Ride::id), label = "ride")]
    ride_id: u64,
    #[validate(required)]
    day: Date,
    #[validate(required, date_format("%H:%M"))]
    time: String,
    #[validate(required, between(1, 100), label = "number of guests")]
    guests: i32,
    #[validate(required)]
    source: BookingSource,
    #[validate(max_length(100))]
    first_name: Option<String>,
    #[validate(required, max_length(100))]
    last_name: String,
    #[transform(lowercase)]
    #[validate(
        required_without(contact_number).message("Enter an email address or a contact number."),
        email,
        max_length(255)
    )]
    email: Option<String>,
    #[validate(max_length(40), PhoneNumber)]
    contact_number: Option<String>,
    #[validate(max_length(300), label = "pick-up")]
    pickup_address: Option<String>,
    #[validate(max_length(300), label = "drop-off")]
    dropoff_address: Option<String>,
    #[validate(max_length(20), label = "flight number")]
    flight_number: Option<String>,
    #[validate(required)]
    status: SeatStatus,
    #[validate(date_format("%Y-%m-%dT%H:%M"), label = "deadline")]
    hold_until: Option<String>,
}

pub async fn create() -> laravel::Result<Page> {
    company().await?;
    let rides: Vec<Value> = rides::all()
        .await?
        .iter()
        .filter_map(|ride| {
            Some(json!({
                "id": ride.id,
                "title": ride.tour_package.title,
                "price_centavos": ride.tour_package.base_price_centavos,
                "time_zone": ride.tour_package.time_zone,
                "has_end": ride.goes_to.is_some(),
                "most": ride.most_guests()?,
            }))
        })
        .collect();

    Ok(inertia::render(
        "rides/Book",
        props! { "rides" => rides, "today" => philippine_time::today()? },
    ))
}

/// The van and the booking are saved together, so a van is never taken for nobody.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<RideBookingForm>,
) -> laravel::Result<Redirect> {
    company().await?;
    let ride = Ride::find_or_fail(form.ride_id).await?;
    let booking = atomically(async || {
        let departure = rides::plan(Some(&actor), ride.tour_package_id, form.day, &form.time, form.guests).await?;
        let mut booking = bookings::create(
            Some(&actor),
            departure.id,
            NewBooking {
                source: form.source,
                agent_id: None,
                affiliate_code: None,
                rate_names: vec![None; usize::try_from(form.guests)?],
                prices: Vec::new(),
                extras: Vec::new(),
                first_name: form.first_name.clone(),
                last_name: form.last_name.clone(),
                customer_id: None,
                email: form.email.clone(),
                contact_number: form.contact_number.clone(),
                seats: form.status.seats(form.hold_until.as_deref())?,
                over_capacity_reason: None,
            },
        )
        .await?;
        update!(booking {
            pickup_address: form.pickup_address.clone(),
            dropoff_address: form.dropoff_address.clone(),
            flight_number: form.flight_number.clone(),
        })
        .await?;

        Ok(booking)
    })
    .await?;
    inertia::flash("toast", format!("Booking {} created.", booking.reference))?;

    Ok(redirect!(show, &booking))
}
