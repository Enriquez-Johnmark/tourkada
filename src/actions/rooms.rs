use std::borrow::Cow;
use std::collections::BTreeMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::audit::{self, Auditable};
use crate::actions::departures::lock;
use crate::http::handlers::guest_lists::{bookings_on, coming};
use crate::models::{AuditAction, AuditArea, Departure, Guest, Room, User};

/// One departure never needs more, and the page stays quick.
const MAX_ROOMS: usize = 200;

/// The rooms of a departure and who sleeps where, as the audit log keeps it. It counts guests and names nobody.
#[derive(Serialize)]
struct Rooming {
    departure: Departure,
    rooms: BTreeMap<String, usize>,
}

impl Auditable for Rooming {
    const AREA: AuditArea = AuditArea::Departure;

    fn audit_id(&self) -> u64 {
        self.departure.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.departure.audit_label()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        let rooms: Vec<String> = self
            .rooms
            .iter()
            .map(|(name, guests)| format!("{name}: {guests}"))
            .collect();

        Ok(json!({ "rooms": rooms }))
    }
}

pub async fn of(departure: &Departure) -> laravel::Result<Vec<Room>> {
    Room::query()
        .filter(Room::departure_id.eq(departure.id))
        .order_by(Room::id.asc())
        .get()
        .await
}

/// Add rooms that are all alike. More than one get a number behind their name, after the ones that are there.
pub async fn add(actor: &User, departure_id: u64, name: &str, sleeps: i32, count: usize) -> laravel::Result<()> {
    db::transaction(async |_| {
        let departure = open(departure_id).await?;
        let rooms = of(&departure).await?;
        let taken = |name: &str| rooms.iter().any(|room| room.name == name);

        if rooms.len() + count > MAX_ROOMS {
            invalid!(count => format!("One departure can have at most {MAX_ROOMS} rooms."));
        }

        let names: Vec<String> = if count == 1 {
            if taken(name) {
                invalid!(name => "This departure has a room with this name already.");
            }

            vec![name.to_owned()]
        } else {
            (1..)
                .map(|number| format!("{name} {number}"))
                .filter(|name| !taken(name))
                .take(count)
                .collect()
        };
        let before = rooming(&departure).await?;

        for name in names {
            create!(Room {
                departure_id: departure.id,
                name: name,
                sleeps: sleeps,
            })
            .await?;
        }

        audit::updated(actor, AuditAction::RoomsChanged, &before, &rooming(&departure).await?).await
    })
    .await
}

/// Remove a room. Whoever slept there is without one again.
pub async fn remove(actor: &User, departure_id: u64, room_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let departure = open(departure_id).await?;
        let before = rooming(&departure).await?;
        let room = Room::query()
            .filter(Room::id.eq(room_id) & Room::departure_id.eq(departure.id))
            .first()
            .await?
            .or_abort(404)?;
        room.delete().await?;

        audit::updated(actor, AuditAction::RoomsChanged, &before, &rooming(&departure).await?).await
    })
    .await
}

/// Who sleeps where. Too many in one room is allowed, because a child can share a bed and the page warns about it.
pub async fn assign(actor: &User, departure_id: u64, places: &[(u64, Option<u64>)]) -> laravel::Result<()> {
    db::transaction(async |_| {
        let departure = open(departure_id).await?;
        let rooms = of(&departure).await?;
        let before = rooming(&departure).await?;

        for booking in bookings_on(&departure).await? {
            for mut guest in booking.guests.iter().cloned() {
                let Some((_, room_id)) = places.iter().find(|(id, _)| *id == guest.id) else {
                    continue;
                };

                if let Some(room_id) = room_id
                    && !rooms.iter().any(|room| room.id == *room_id)
                {
                    invalid!(guests => "One of these rooms was removed. Reload the page.");
                }

                if guest.room_id != *room_id {
                    update!(guest { room_id: *room_id }).await?;
                }
            }
        }

        audit::updated(actor, AuditAction::RoomsChanged, &before, &rooming(&departure).await?).await
    })
    .await
}

async fn open(departure_id: u64) -> laravel::Result<Departure> {
    let departure = lock(departure_id).await?;

    if departure.status.is_final() {
        invalid!(status => format!("This departure is {}, so its rooms can't change.", departure.status.word()));
    }

    Ok(departure)
}

async fn rooming(departure: &Departure) -> laravel::Result<Rooming> {
    let bookings = bookings_on(departure).await?;
    let guests: Vec<&Guest> = bookings.iter().flat_map(|booking| coming(booking, true)).collect();

    Ok(Rooming {
        departure: departure.clone(),
        rooms: of(departure)
            .await?
            .into_iter()
            .map(|room| {
                let sleeping = guests.iter().filter(|guest| guest.room_id == Some(room.id)).count();

                (room.name, sleeping)
            })
            .collect(),
    })
}
