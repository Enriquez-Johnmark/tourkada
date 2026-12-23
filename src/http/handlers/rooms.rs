use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{self, audit};
use crate::csv;
use crate::http::handlers::guest_lists::{bookings_on, coming};
use crate::models::{AuditAction, Departure, Guest, PortalPolicy, Room, SeatState, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewRooms {
    #[validate(required, max_length(60))]
    name: String,
    #[validate(required, between(1, 20), label = "number of guests")]
    sleeps: i32,
    #[validate(required, between(1, 50), label = "number of rooms")]
    count: usize,
}

/// Who shares a room, for a trip with a night.
pub async fn index(mut departure: Departure) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;

    let now = laravel::now().timestamp();
    let rooms = actions::rooms::of(&departure).await?;
    let guests: Vec<Value> = bookings_on(&departure)
        .await?
        .iter()
        .flat_map(|booking| {
            coming(booking, true).map(|guest| {
                json!({
                    "id": guest.id,
                    "name": guest.name(),
                    "booking": booking.reference,
                    "is_held": guest.state_at(now) == SeatState::Held,
                    // A booking that moved here may still name a room of its old date...
                    "room_id": room_of(guest, &rooms).map(|room| room.id),
                })
            })
        })
        .collect();

    Ok(inertia::render(
        "departures/Rooms",
        props! {
            "rooms" => rooms.iter().map(|room| json!({ "id": room.id, "name": room.name, "sleeps": room.sleeps })).collect::<Vec<_>>(),
            "guests" => guests,
            "nights" => (departure.last_day() - departure.departs_on).get_days(),
            "can_change" => !departure.status.is_final(),
            "departure" => json!({
                "id": departure.id,
                "title": departure.tour_package.title,
                "departs_on": departure.departs_on,
                "last_day": departure.last_day(),
            }),
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<NewRooms>,
) -> laravel::Result<Redirect> {
    actions::rooms::add(&actor, departure.id, &form.name, form.sleeps, form.count).await?;
    inertia::flash("toast", if form.count == 1 { "Room added." } else { "Rooms added." })?;

    Ok(redirect!(index, &departure))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    room: Room,
) -> laravel::Result<Redirect> {
    actions::rooms::remove(&actor, departure.id, room.id).await?;
    inertia::flash("toast", format!("{} removed.", room.name))?;

    Ok(redirect!(index, &departure))
}

/// The list for the hotel, which has no more about a guest than their name and nationality.
pub async fn export(Authenticated(actor): Authenticated<User>, mut departure: Departure) -> laravel::Result<Download> {
    departure.load(Departure::tour_package).await?;

    let rooms = actions::rooms::of(&departure).await?;
    let bookings = bookings_on(&departure).await?;
    let guests: Vec<(&str, &Guest)> = bookings
        .iter()
        .flat_map(|booking| coming(booking, true).map(|guest| (booking.reference.as_str(), guest)))
        .collect();
    let mut rows = csv::row(["Room", "Sleeps", "Guest", "Nationality", "Booking"]);
    let mut add = |name: &str, sleeps: &str, room: Option<u64>| {
        for (reference, guest) in &guests {
            if room_of(guest, &rooms).map(|room| room.id) == room {
                rows.push_str(&csv::row([
                    name,
                    sleeps,
                    &guest.name().unwrap_or_default(),
                    guest.nationality.as_deref().unwrap_or_default(),
                    reference,
                ]));
            }
        }
    };

    for room in &rooms {
        add(&room.name, &room.sleeps.to_string(), Some(room.id));
    }

    add("No room", "", None);
    audit::changed(
        Some(&actor),
        AuditAction::GuestListExported,
        &departure,
        None,
        json!({ "guests": guests.len() }),
    )
    .await?;

    Ok(csv::download(
        format!("rooms-{}-{}.csv", departure.tour_package.slug, departure.departs_on),
        &rows,
    ))
}

/// The guest's room on this departure.
pub fn room_of<'a>(guest: &Guest, rooms: &'a [Room]) -> Option<&'a Room> {
    rooms.iter().find(|room| Some(room.id) == guest.room_id)
}
