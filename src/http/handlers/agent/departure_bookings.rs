use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::bookings::{NewBooking, Seats};
use crate::actions::{self, discounts, seats};
use crate::http::handlers::agent::bookings::{self, trip};
use crate::http::handlers::departure_bookings::{SeatCount, rate_names};
use crate::mail::long_day;
use crate::models::{AffiliateCode, BookingSource, Departure, PortalPolicy, User};
use crate::rules::PhoneNumber;

#[laravel::input]
#[validate(authorize(PortalPolicy::book_as_agent))]
pub struct AgentBookingForm {
    #[validate(max_items(50))]
    seats: Vec<SeatCount>,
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
    #[validate(max_length(20), label = "affiliate code")]
    affiliate_code: Option<String>,
}

pub async fn create(Authenticated(agent): Authenticated<User>, mut departure: Departure) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;
    // One that isn't on sale is the company's own business...
    laravel::abort_unless(departure.takes_bookings()? && !departure.is_private, 404)?;

    let mut codes: Vec<Value> = Vec::new();

    for code in AffiliateCode::query()
        .filter(AffiliateCode::agent_id.eq(agent.id) & AffiliateCode::is_active.eq(true))
        .order_by(AffiliateCode::code.asc())
        .get()
        .await?
    {
        codes.push(json!({ "code": code.code, "discount": discounts::of_code(&code).await? }));
    }

    Ok(inertia::render(
        "agent/NewBooking",
        props! {
            "codes" => codes,
            "rates" => departure.rates(),
            "seats_left" => i64::from(departure.capacity) - seats::taken_on(&departure).await?.total(),
            "opens_on" => departure.opens_on()?,
            "is_open" => departure.booking_cutoff()? > laravel::now().timestamp(),
            "departure" => trip(&departure),
        },
    ))
}

/// An agent only ever holds seats. A Manager confirms them.
pub async fn store(
    Authenticated(agent): Authenticated<User>,
    mut departure: Departure,
    Valid(form): Valid<AgentBookingForm>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(!departure.is_private, 404)?;
    departure.load(Departure::tour_package).await?;

    if let Some(day) = departure.opens_on()? {
        invalid!(status => format!("Booking for this date opens on {}.", long_day(day)));
    }

    let booking = actions::bookings::create(
        Some(&agent),
        departure.id,
        NewBooking {
            source: BookingSource::Agent,
            agent_id: Some(agent.id),
            affiliate_code: form.affiliate_code,
            rate_names: rate_names(&form.seats)?,
            prices: Vec::new(),
            extras: Vec::new(),
            first_name: form.first_name,
            last_name: form.last_name,
            customer_id: None,
            email: form.email,
            contact_number: form.contact_number,
            seats: Seats::Hold(None),
            over_capacity_reason: None,
        },
    )
    .await?;

    inertia::flash(
        "toast",
        format!(
            "Booking {} is waiting for the company to confirm it. Add the other guests' details when you have them.",
            booking.reference
        ),
    )?;

    Ok(redirect!(bookings::show, &booking))
}
