use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::actions::seats::{self, Taken};
use crate::actions::{check_ins, conversations, invoices, payment_matching, payments, trip_reports, vehicles};
use crate::http::handlers::bookings::needs_answer;
use crate::models::{Booking, Departure, DepartureStatus, GuestEmail, GuestEmailStatus, SeatState};
use crate::philippine_time;

/// How far ahead the page looks.
const DAYS_AHEAD: i64 = 7;

/// How many departures that nobody completed are named. The rest are counted.
const NAMED: usize = 5;

/// What the office has to do and know today.
pub async fn page() -> laravel::Result<Page> {
    let today = philippine_time::today()?;
    let will_run = || Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]);
    let soon = Departure::query()
        .with((Departure::tour_package, Departure::staff, Departure::vehicles))
        .filter(will_run() & Departure::departs_on.le(today + DAYS_AHEAD.days()))
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let to_decide = Departure::query()
        .with((Departure::tour_package, Departure::staff))
        .filter(
            Departure::status.eq(DepartureStatus::Scheduled)
                & Departure::departs_on.ge(today)
                & Departure::decision_on.le(today),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let ids: Vec<u64> = soon.iter().chain(&to_decide).map(|departure| departure.id).collect();
    let taken = seats::taken(&ids).await?;
    let (mut now, mut coming, mut unfinished) = (Vec::new(), Vec::new(), Vec::new());
    let mut crowded = Vec::new();

    for departure in &soon {
        let mut row = summary(departure, &taken);
        let guests = taken.get(&departure.id).map_or(0, |taken| taken.total());
        let shortages = vehicles::shortages(departure.vehicles.iter(), guests);

        if !shortages.is_empty() && departure.last_day() >= today {
            let mut row = row.clone();
            row["shortages"] = json!(shortages);
            crowded.push(row);
        }

        if departure.departs_on > today {
            coming.push(row);
        } else if departure.last_day() >= today {
            row["unmarked"] = json!(check_ins::unmarked(departure).await?);
            now.push(row);
        } else {
            unfinished.push(row);
        }
    }

    let mut undecided = Vec::new();

    for departure in &to_decide {
        let confirmed = taken.get(&departure.id).map_or(0, |taken| taken.confirmed);

        if departure.needs_decision(confirmed)? {
            undecided.push(summary(departure, &taken));
        }
    }

    Ok(inertia::render(
        "Today",
        props! {
            "today" => today,
            "now" => now,
            "coming" => coming,
            "undecided" => undecided,
            "crowded" => crowded,
            "more_unfinished" => unfinished.len().saturating_sub(NAMED),
            "unfinished" => unfinished.into_iter().take(NAMED).collect::<Vec<_>>(),
            "waiting" => json!({
                "messages": conversations::waiting().await?,
                "payments": payments::to_check().await?,
                "to_match": payment_matching::to_do().await?,
                "invoices": invoices::to_write().await?,
                "requests": Booking::query().filter(needs_answer()).count().await?,
                "held": Booking::query().filter(Booking::in_state(SeatState::Held)).count().await?,
                "incidents": trip_reports::open_incidents().await?,
                "failed_emails": GuestEmail::query()
                    .filter(GuestEmail::status.eq(GuestEmailStatus::Failed))
                    .count()
                    .await?,
            }),
        },
    ))
}

/// Needs the package and the staff.
fn summary(departure: &Departure, taken: &HashMap<u64, Taken>) -> Value {
    let staff: Vec<&str> = departure.staff.iter().map(|person| person.name.as_str()).collect();

    json!({
        "id": departure.id,
        "title": departure.tour_package.title,
        "meeting_point": departure.tour_package.meeting_point,
        "departs_on": departure.departs_on,
        "last_day": departure.last_day(),
        "departure_time": departure.departure_time,
        "time_zone": departure.time_zone,
        "decision_on": departure.decision_on,
        "min_pax": departure.min_pax,
        "capacity": departure.capacity,
        "seats": taken.get(&departure.id).copied().unwrap_or_default(),
        "staff": staff,
    })
}
