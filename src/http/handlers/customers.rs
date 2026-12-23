use std::collections::HashMap;

use laravel::db::{self, Condition};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::bookings;
use crate::models::{Booking, Departure, Guest};
use crate::philippine_time;

#[laravel::query]
pub struct CustomerFilters {
    #[default]
    search: String,
}

/// Everyone who booked, once each, with the newest booking first. Someone is recognised by their email address, or by
/// their number when they gave no address.
pub async fn index(Query(filters): Query<CustomerFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let mut query = Guest::query().filter(
        Guest::is_lead.eq(true)
            & Condition::from(db::raw!(
                "guests.person IS NOT NULL AND NOT EXISTS (
                     SELECT 1 FROM guests newer
                     WHERE newer.is_lead AND newer.person = guests.person AND newer.id > guests.id)"
            )),
    );

    if !search.is_empty() {
        query = query.filter(bookings::is_guest(search));
    }

    let page = query.order_by(Guest::id.desc()).paginate(25).await?.with_query_string();
    let ids: Vec<u64> = page.items().iter().map(|guest| guest.id).collect();
    let trips = trips_of(&ids).await?;

    Ok(inertia::render(
        "customers/Index",
        props! {
            "customers" => page.map(|guest| {
                let mut row = contact(&guest);
                row["trips"] = trips.get(&guest.id).cloned().unwrap_or_default();

                row
            }),
            "search" => search,
        },
    ))
}

/// One customer with every booking they made. The address has a guest's ID, because logs keep addresses.
pub async fn show(guest: Guest) -> laravel::Result<Page> {
    let bookings = Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .filter(made_by(guest.id))
        .order_by(Booking::id.desc())
        .paginate(25)
        .await?;

    if bookings.items().is_empty() {
        return Err(laravel::abort(404));
    }

    Ok(inertia::render(
        "customers/Show",
        props! {
            "customer" => contact(&guest),
            "trips" => trips_of(&[guest.id]).await?.remove(&guest.id),
            "bookings" => bookings.map(|booking| bookings::summary(&booking)),
        },
    ))
}

fn contact(guest: &Guest) -> Value {
    json!({
        "id": guest.id,
        "name": guest.name(),
        "email": guest.email,
        "contact_number": guest.contact_number,
        "whatsapp_number": guest.whatsapp_number,
        "nationality": guest.nationality,
    })
}

/// Bookings whose lead guest is the same person as this guest.
pub fn made_by(guest_id: u64) -> Condition {
    Booking::guests.exists_where(
        Guest::is_lead.eq(true)
            & Condition::from(db::raw!(
                "guests.person = (SELECT known.person FROM guests known WHERE known.id = {guest_id})"
            )),
    )
}

/// For each of these guests: how often they booked and travelled, and their last and next trips.
async fn trips_of(guest_ids: &[u64]) -> laravel::Result<HashMap<u64, Value>> {
    if guest_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let today = philippine_time::today()?;
    let rows = db::query!(
        "SELECT known.id,
                count(*) AS bookings,
                count(*) FILTER (WHERE travels AND departs_on < {today}) AS travelled,
                (max(departs_on) FILTER (WHERE travels AND departs_on < {today}))::text AS last_on,
                (min(departs_on) FILTER (WHERE travels AND departs_on >= {today}))::text AS next_on
         FROM guests known
         JOIN (
             SELECT guests.person, departures.departs_on,
                    guests.confirmed_at IS NOT NULL AND guests.cancelled_at IS NULL AND guests.no_show_at IS NULL
                        AND departures.status <> 'cancelled' AS travels
             FROM guests
             JOIN bookings ON bookings.id = guests.booking_id
             JOIN departures ON departures.id = bookings.departure_id
             WHERE guests.is_lead
         ) made ON made.person = known.person
         WHERE known.id IN ({...guest_ids})
         GROUP BY known.id"
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| {
            Ok((
                row.try_get::<i64>("id")?.try_into()?,
                json!({
                    "bookings": row.try_get::<i64>("bookings")?,
                    "travelled": row.try_get::<i64>("travelled")?,
                    "last_on": row.try_get::<Option<String>>("last_on")?,
                    "next_on": row.try_get::<Option<String>>("next_on")?,
                }),
            ))
        })
        .collect()
}
