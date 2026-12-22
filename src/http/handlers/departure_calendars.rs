use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::actions::seats;
use crate::http::handlers::departures::package_names;
use crate::models::{BlackoutDate, Departure, DepartureStatus};
use crate::philippine_time;

#[laravel::query]
pub struct CalendarFilters {
    /// A month such as "2027-01".
    month: Option<String>,
    package: Option<u64>,
}

pub async fn show(Query(filters): Query<CalendarFilters>) -> laravel::Result<Page> {
    let today = philippine_time::today()?;
    let first = filters
        .month
        .and_then(|month| format!("{month}-01").parse::<Date>().ok())
        .filter(|day| (2000..=2100).contains(&day.year()))
        .unwrap_or(today)
        .first_of_month();
    let last = first.last_of_month();
    let mut query = Departure::query().with(Departure::tour_package).filter(
        Departure::departs_on.between(first, last)
            & Departure::status.is_not_in([DepartureStatus::Cancelled, DepartureStatus::Moved]),
    );

    if let Some(id) = filters.package {
        query = query.filter(Departure::tour_package_id.eq(id));
    }

    let departures = query
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let ids: Vec<u64> = departures.iter().map(|departure| departure.id).collect();
    let blackouts = BlackoutDate::query()
        .filter(BlackoutDate::starts_on.le(last) & BlackoutDate::ends_on.ge(first))
        .order_by(BlackoutDate::starts_on.asc())
        .get()
        .await?;
    let month = |day: Date| day.strftime("%Y-%m").to_string();

    Ok(inertia::render(
        "departures/Calendar",
        props! {
            "seats" => seats::taken(&ids).await?,
            "departures" => departures,
            "blackouts" => blackouts,
            "packages" => package_names().await?,
            "package" => filters.package,
            "first" => first,
            "last" => last,
            "today" => today,
            "previous_month" => month(first - 1.day()),
            "next_month" => month(last + 1.day()),
        },
    ))
}
