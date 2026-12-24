use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{self, bookings::NewBooking, seats};
use crate::http::handlers::bookings::{self, Returning, SeatStatus};
use crate::models::{BookingSource, Departure, PortalPolicy, User};
use crate::rules::PhoneNumber;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewBookingForm {
    #[validate(required)]
    source: BookingSource,
    #[validate(max_items(50))]
    seats: Vec<SeatCount>,
    #[validate(max_length(100))]
    first_name: Option<String>,
    #[validate(required, max_length(100))]
    last_name: String,
    /// A guest that they were on an earlier booking.
    customer_id: Option<u64>,
    #[transform(lowercase)]
    #[validate(
        required_without(contact_number).message("Enter an email address or a contact number."),
        email,
        max_length(255)
    )]
    email: Option<String>,
    #[validate(max_length(40), PhoneNumber)]
    contact_number: Option<String>,
    #[validate(max_length(20), label = "affiliate code")]
    affiliate_code: Option<String>,
    #[validate(required)]
    status: SeatStatus,
    #[validate(date_format("%Y-%m-%dT%H:%M"), label = "deadline")]
    hold_until: Option<String>,
    #[validate(max_length(500), label = "reason")]
    over_capacity_reason: Option<String>,
}

/// How many guests pay one of the package's prices.
#[laravel::input]
pub struct SeatCount {
    rate_name: Option<String>,
    #[validate(required, min_value(0), max_value(1000), label = "number of guests")]
    count: usize,
}

/// One rate for each guest.
pub fn rate_names(seats: &[SeatCount]) -> laravel::Result<Vec<Option<String>>> {
    let names: Vec<Option<String>> = seats
        .iter()
        .flat_map(|seats| std::iter::repeat_n(seats.rate_name.clone(), seats.count))
        .collect();

    if names.is_empty() {
        invalid!(seats => "Add at least one guest.");
    }

    if names.len() > 1000 {
        invalid!(seats => "One booking can have at most 1,000 guests.");
    }

    Ok(names)
}

pub async fn create(mut departure: Departure, Query(returning): Query<Returning>) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;

    Ok(inertia::render(
        "bookings/New",
        props! {
            "rates" => departure.rates(),
            "included_guests" => departure.included_guests,
            "seats" => seats::taken_on(&departure).await?,
            "is_open" => departure.takes_bookings()?,
            "can_hold" => departure.booking_cutoff()? > laravel::now().timestamp(),
            "customer" => returning.contact().await?,
            "departure" => departure,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<NewBookingForm>,
) -> laravel::Result<Redirect> {
    let booking = actions::bookings::create(
        Some(&actor),
        departure.id,
        NewBooking {
            source: form.source,
            agent_id: None,
            affiliate_code: form.affiliate_code,
            rate_names: rate_names(&form.seats)?,
            prices: Vec::new(),
            extras: Vec::new(),
            first_name: form.first_name,
            last_name: form.last_name,
            customer_id: form.customer_id,
            email: form.email,
            contact_number: form.contact_number,
            seats: form.status.seats(form.hold_until.as_deref())?,
            over_capacity_reason: form.over_capacity_reason,
        },
    )
    .await?;

    let about_code = if booking.affiliate_code_id.is_some() && booking.code_discount.is_none() {
        " The code gives no discount today, but the agent gets the referral."
    } else {
        ""
    };
    inertia::flash(
        "toast",
        format!(
            "Booking {} created. Add the other guests' details when you have them.{about_code}",
            booking.reference
        ),
    )?;

    Ok(redirect!(bookings::show, &booking))
}
