use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::{agent, companies, packages, setup};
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
        return Ok(redirect!(packages::index).into_response());
    }

    if user.can(PortalPolicy::book_as_agent, ()).await? {
        return Ok(redirect!(agent::bookings::index).into_response());
    }

    let departures: Vec<Value> = Departure::query()
        .with(Departure::tour_package)
        .has_where(Departure::staff, User::id.eq(user.id))
        .filter(Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]))
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?
        .iter()
        .map(|departure| {
            json!({
                "id": departure.id,
                "title": departure.tour_package.title,
                "meeting_point": departure.tour_package.meeting_point,
                "departs_on": departure.departs_on,
                "last_day": departure.last_day(),
                "departure_time": departure.departure_time,
                "status": departure.status,
            })
        })
        .collect();

    Ok(inertia::render(
        "Home",
        props! {
            "departures" => departures,
            "today" => philippine_time::today()?,
        },
    )
    .into_response())
}
