use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::guest_emails;
use crate::models::{Booking, Departure, Guest, GuestEmail, GuestEmailKind, GuestEmailStatus};

/// Everyone on a departure who can be written to, and who can't and why.
pub async fn show(mut departure: Departure) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;

    let bookings = guest_emails::bookings_on(departure.id).await?;
    let confirmed_at: HashMap<u64, Timestamp> = GuestEmail::query()
        .filter(
            GuestEmail::booking_id.is_in(bookings.iter().map(|booking| booking.id))
                & GuestEmail::kind.eq(GuestEmailKind::Confirmation)
                & GuestEmail::status.is_in([GuestEmailStatus::Queued, GuestEmailStatus::Sent]),
        )
        .order_by(GuestEmail::id.asc())
        .get()
        .await?
        .iter()
        .map(|email| (email.booking_id, email.created_at))
        .collect();
    let rows: Vec<Value> = bookings
        .iter()
        .map(|booking| {
            json!({
                "id": booking.id,
                "reference": booking.reference,
                "lead_guest": booking.guests.iter().find(|guest| guest.is_lead).and_then(Guest::name),
                "guests": booking.guests.iter().filter(|guest| guest.cancelled_at.is_none()).count(),
                "state": booking.state(),
                "recipient": guest_emails::recipient(booking),
                "confirmation_sent_at": confirmed_at.get(&booking.id),
            })
        })
        .collect();

    Ok(inertia::render(
        "departures/Emails",
        props! {
            "bookings" => rows,
            "takes_bookings" => departure.takes_bookings()?,
            "departure" => departure,
        },
    ))
}

/// The chosen bookings, which must all be on this departure.
pub async fn chosen(departure: &Departure, ids: &[u64]) -> laravel::Result<Vec<Booking>> {
    let mut bookings = guest_emails::bookings_on(departure.id).await?;
    bookings.retain(|booking| ids.contains(&booking.id));

    if bookings.is_empty() || bookings.len() < ids.len() {
        invalid!(booking_ids => "Someone changed these bookings. Reload the page and choose again.");
    }

    Ok(bookings)
}
