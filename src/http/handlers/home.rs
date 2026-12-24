use std::collections::HashMap;

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::actions::{boats, pickups};
use crate::http::handlers::guest_lists::coming;
use crate::http::handlers::{agent, companies, setup, today};
use crate::models::{Departure, DepartureStatus, PortalPolicy, User};
use crate::philippine_time;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.can(PortalPolicy::manage_companies, ()).await? {
        return Ok(redirect!(companies::index).into_response());
    }

    if user.can(PortalPolicy::manage_company, ()).await? && !setup::missing_steps().await?.is_empty() {
        return Ok(redirect!(setup::show).into_response());
    }

    if user.can(PortalPolicy::manage_packages, ()).await? {
        return Ok(today::page().await?.into_response());
    }

    if user.can(PortalPolicy::book_as_agent, ()).await? {
        return Ok(redirect!(agent::bookings::index).into_response());
    }

    let departures = Departure::query()
        .with(Departure::tour_package)
        .has_where(Departure::staff, User::id.eq(user.id))
        .filter(Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]))
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let kept: Vec<Option<Timestamp>> = departures
        .iter()
        .map(Departure::kept_until)
        .collect::<laravel::Result<_>>()?;
    let mut rides = HashMap::new();

    // Only from the day before, as with the list of guests...
    for (departure, _) in departures
        .iter()
        .zip(&kept)
        .filter(|(departure, kept)| departure.is_ride() && kept.is_some())
    {
        if let Some(ride) = ride_of(departure).await? {
            rides.insert(departure.id, ride);
        }
    }

    let departures: Vec<Value> = departures
        .iter()
        .map(|departure| {
            json!({
                "ride": rides.get(&departure.id),
                "id": departure.id,
                "title": departure.tour_package.title,
                "meeting_point": departure.tour_package.meeting_point,
                "departs_on": departure.departs_on,
                "last_day": departure.last_day(),
                "departure_time": departure.departure_time,
                "time_zone": departure.time_zone,
                "status": departure.status,
            })
        })
        .collect();

    Ok(inertia::render(
        "Home",
        props! {
            "departures" => departures,
            // As long as one of the trips stays on the phone, so does the way to it...
            "kept_until" => kept.into_iter().flatten().max(),
            "today" => philippine_time::today()?,
        },
    )
    .into_response())
}

/// Who a driver picks up, where and from which flight, if someone is confirmed (D-145).
async fn ride_of(departure: &Departure) -> laravel::Result<Option<Value>> {
    let Some(booking) = boats::booking_of(departure.id).await? else {
        return Ok(None);
    };
    let guests: Vec<_> = coming(&booking, false).collect();
    let (Some(lead), Some(mut ride)) = (guests.first(), pickups::ride_of(&booking, departure)) else {
        return Ok(None);
    };
    ride["name"] = json!(lead.name());
    ride["contact_number"] = json!(lead.contact_number);
    ride["guests"] = json!(guests.len());

    Ok(Some(ride))
}
