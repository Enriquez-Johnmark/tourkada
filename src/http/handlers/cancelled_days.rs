use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

use crate::actions::{departures, seats};
use crate::models::{Departure, DepartureStatus, PortalPolicy, User};
use crate::philippine_time;

#[laravel::query]
pub struct DayQuery {
    /// Today when empty.
    day: Option<Date>,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct CancelledDayForm {
    #[validate(required)]
    day: Date,
    #[validate(required, max_length(500))]
    reason: String,
    #[validate(required.message("Choose the trips that won't run."), max_items(500), distinct)]
    departure_ids: Vec<u64>,
}

/// The trips that leave on a day, to cancel them in one step.
pub async fn create(Query(query): Query<DayQuery>) -> laravel::Result<Page> {
    let today = philippine_time::today()?;
    let day = query.day.unwrap_or(today).max(today);
    let running = Departure::query()
        .with(Departure::tour_package)
        .filter(
            Departure::departs_on.eq(day)
                & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]),
        )
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let ids: Vec<u64> = running.iter().map(|departure| departure.id).collect();
    let taken = seats::taken(&ids).await?;
    let trips = running
        .iter()
        .map(|departure| {
            Ok(json!({
                "id": departure.id,
                "title": departure.tour_package.title,
                "departure_time": departure.departure_time,
                "time_zone": departure.time_zone,
                "guests": taken.get(&departure.id).map_or(0, |taken| taken.total()),
                "has_left": departure.has_left()?,
            }))
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    Ok(inertia::render(
        "departures/CancelDay",
        props! { "day" => day, "today" => today, "trips" => trips },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<CancelledDayForm>,
) -> laravel::Result<Redirect> {
    let count = departures::cancel_day(&actor, form.day, &form.departure_ids, &form.reason).await?;
    let trips = if count == 1 {
        "1 trip is".to_owned()
    } else {
        format!("{count} trips are")
    };
    inertia::flash("toast", format!("{trips} cancelled. The guests get an email now."))?;

    Ok(Redirect::to("/departures?show=cancelled"))
}
