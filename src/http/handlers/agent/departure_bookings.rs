use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::bookings::{NewBooking, Seats};
use crate::actions::{self, seats};
use crate::http::handlers::agent::bookings::{self, trip};
use crate::http::handlers::departure_bookings::{SeatCount, rate_names};
use crate::models::{BookingSource, Departure, PortalPolicy, User, rates_of};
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
}

pub async fn create(mut departure: Departure) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;
    // One that isn't on sale is the company's own business...
    laravel::abort_unless(departure.takes_bookings()?, 404)?;

    Ok(inertia::render(
        "agent/NewBooking",
        props! {
            "rates" => rates_of(&departure.tour_package),
            "seats_left" => i64::from(departure.capacity) - seats::taken_on(&departure).await?.total(),
            "is_open" => departure.booking_cutoff()? > laravel::now().timestamp(),
            "departure" => trip(&departure),
        },
    ))
}

/// An agent only ever holds seats. A Manager confirms them.
pub async fn store(
    Authenticated(agent): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<AgentBookingForm>,
) -> laravel::Result<Redirect> {
    let booking = actions::bookings::create(
        &agent,
        departure.id,
        NewBooking {
            source: BookingSource::Agent,
            agent_id: Some(agent.id),
            rate_names: rate_names(&form.seats)?,
            first_name: form.first_name,
            last_name: form.last_name,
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
