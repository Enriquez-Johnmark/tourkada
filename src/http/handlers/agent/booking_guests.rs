use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::actions::bookings::{NewGuest, Seats};
use crate::http::handlers::agent::bookings::{self, trip};
use crate::http::handlers::booking_guests::{GuestForm, ONE_NAME, edit_page, save};
use crate::models::{Booking, Departure, Guest, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::book_as_agent))]
pub struct AgentGuestForm {
    #[validate(max_length(100))]
    first_name: Option<String>,
    #[validate(max_length(100))]
    last_name: Option<String>,
    #[validate(max_length(60), label = "price")]
    rate_name: Option<String>,
}

pub async fn create(mut booking: Booking) -> laravel::Result<Page> {
    booking.load(Booking::departure.with(Departure::tour_package)).await?;

    Ok(inertia::render(
        "agent/AddGuest",
        props! {
            "booking" => serde_json::json!({ "id": booking.id, "reference": booking.reference }),
            "rates" => booking.rates,
            "departure" => trip(&booking.departure),
        },
    ))
}

pub async fn store(
    Authenticated(agent): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<AgentGuestForm>,
) -> laravel::Result<Redirect> {
    if form.first_name.is_some() && form.last_name.is_none() {
        invalid!(last_name => ONE_NAME);
    }

    actions::bookings::add_guest(
        Some(&agent),
        booking.id,
        NewGuest {
            rate_name: form.rate_name,
            extras: Vec::new(),
            first_name: form.first_name,
            last_name: form.last_name,
            seats: Seats::Hold(None),
            over_capacity_reason: None,
        },
    )
    .await?;
    inertia::flash("toast", "Guest added. The company confirms their seat.")?;

    Ok(redirect!(bookings::show, &booking))
}

pub async fn edit(booking: Booking, guest: Guest) -> Page {
    edit_page(&booking, &guest, "/agent/bookings", None)
}

pub async fn update(
    Authenticated(agent): Authenticated<User>,
    mut booking: Booking,
    guest: Guest,
    Valid(mut form): Valid<GuestForm>,
) -> laravel::Result<Redirect> {
    booking.load(Booking::departure).await?;

    if !booking.departure.is_upcoming()? {
        invalid!(status => "The trip has left or was called off. Ask the company to change this guest.");
    }

    // A Manager decides about prices...
    form.rate_name = guest.rate_name.clone();
    save(Some(&agent), booking.id, guest.id, &form).await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(bookings::show, &booking))
}
