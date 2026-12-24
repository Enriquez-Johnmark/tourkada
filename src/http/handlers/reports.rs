use std::collections::HashMap;

use laravel::db;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::costs::{self, Money};
use crate::actions::{seats, visits};
use crate::csv;
use crate::models::{BookingSource, Departure, DepartureStatus};
use crate::philippine_time;

const LONGEST_PERIOD_DAYS: i64 = 366;

/// Departures from one day to another. Without days, the current month.
#[laravel::query]
pub struct Period {
    from: Option<Date>,
    to: Option<Date>,
}

impl Period {
    pub fn days(&self) -> laravel::Result<(Date, Date)> {
        let from = match self.from {
            Some(day) => day,
            None => philippine_time::today()?.first_of_month(),
        };
        let to = self.to.unwrap_or_else(|| from.last_of_month());

        Ok((from, to.clamp(from, from.saturating_add(LONGEST_PERIOD_DAYS.days()))))
    }
}

#[derive(Serialize)]
struct Row {
    id: u64,
    title: String,
    departs_on: Date,
    status: DepartureStatus,
    capacity: i64,
    confirmed: i64,
    held: i64,
    cancelled: i64,
    arrived: i64,
    no_shows: i64,
    money: Money,
}

impl Row {
    /// A departure that was called off offered no seats in the end.
    fn runs(&self) -> bool {
        !matches!(self.status, DepartureStatus::Cancelled | DepartureStatus::Moved)
    }
}

#[derive(Default, Serialize)]
struct Totals {
    departures: usize,
    called_off: usize,
    capacity: i64,
    confirmed: i64,
    held: i64,
    cancelled: i64,
    no_shows: i64,
}

#[derive(Serialize)]
struct SourceRow {
    source: BookingSource,
    bookings: i64,
    guests: i64,
}

#[derive(Serialize)]
struct AgentRow {
    name: String,
    bookings: i64,
    guests: i64,
    points: i64,
}

pub async fn show(Query(period): Query<Period>) -> laravel::Result<Page> {
    let (from, to) = period.days()?;
    let rows = rows(from, to).await?;
    let (running, called_off): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(|row| row.runs());
    let sum = |field: fn(&Row) -> i64| running.iter().map(|row| field(row)).sum();
    let totals = Totals {
        departures: running.len(),
        called_off: called_off.len(),
        capacity: sum(|row| row.capacity),
        confirmed: sum(|row| row.confirmed),
        held: sum(|row| row.held),
        cancelled: sum(|row| row.cancelled),
        no_shows: sum(|row| row.no_shows),
    };
    let ids: Vec<u64> = running.iter().map(|row| row.id).collect();

    Ok(inertia::render(
        "reports/Trips",
        props! {
            "from" => from,
            "to" => to,
            "today" => philippine_time::today()?,
            "totals" => totals,
            // Of every departure, because a boat can cost money even when the trip is called off...
            "money" => rows.iter().fold(Money::default(), |money, row| money + row.money),
            "visits" => visits::between(from, to).await?,
            "sources" => sources(&ids).await?,
            "agents" => agents(&ids).await?,
            "departures" => rows,
        },
    ))
}

pub async fn export(Query(period): Query<Period>) -> laravel::Result<Download> {
    let (from, to) = period.days()?;
    let mut file = csv::row([
        "Date",
        "Package",
        "Status",
        "Seats",
        "Confirmed",
        "Held",
        "Cancelled guests",
        "Arrived",
        "No-shows",
        "Guests owe (PHP)",
        "Government and port fees (PHP)",
        "Costs (PHP)",
        "Profit (PHP)",
    ]);

    for row in rows(from, to).await? {
        file.push_str(&csv::row([
            &row.departs_on.to_string(),
            &row.title,
            row.status.word(),
            &row.capacity.to_string(),
            &row.confirmed.to_string(),
            &row.held.to_string(),
            &row.cancelled.to_string(),
            &row.arrived.to_string(),
            &row.no_shows.to_string(),
            &amount(row.money.owed_centavos),
            &amount(row.money.fees_centavos),
            &amount(row.money.costs_centavos),
            &amount(row.money.profit_centavos),
        ]));
    }

    Ok(csv::download(format!("departures-{from}-to-{to}.csv"), &file))
}

/// Without the sign of the peso, so that a spreadsheet can add it up.
pub fn amount(centavos: i64) -> String {
    format!(
        "{}{}.{:02}",
        if centavos < 0 { "-" } else { "" },
        centavos.abs() / 100,
        centavos.abs() % 100
    )
}

/// Every departure in the period that was ever on sale, in order of date.
async fn rows(from: Date, to: Date) -> laravel::Result<Vec<Row>> {
    let departures = Departure::query()
        .with(Departure::tour_package)
        .filter(Departure::departs_on.between(from, to) & Departure::status.ne(DepartureStatus::Draft))
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let ids: Vec<u64> = departures.iter().map(|departure| departure.id).collect();
    let taken = seats::taken(&ids).await?;
    let outcomes = outcomes(&ids).await?;
    let money = costs::money(&departures).await?;

    Ok(departures
        .iter()
        .map(|departure| {
            let seats = taken.get(&departure.id).copied().unwrap_or_default();
            let outcome = outcomes.get(&departure.id).copied().unwrap_or_default();

            Row {
                id: departure.id,
                title: departure.tour_package.title.clone(),
                departs_on: departure.departs_on,
                status: departure.status,
                capacity: departure.capacity.into(),
                confirmed: seats.confirmed,
                held: seats.held,
                cancelled: outcome.cancelled,
                arrived: outcome.arrived,
                no_shows: outcome.no_shows,
                money: money.get(&departure.id).copied().unwrap_or_default(),
            }
        })
        .collect())
}

#[derive(Clone, Copy, Default)]
struct Outcome {
    cancelled: i64,
    arrived: i64,
    no_shows: i64,
}

async fn outcomes(departure_ids: &[u64]) -> laravel::Result<HashMap<u64, Outcome>> {
    if departure_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows = db::query!(
        "SELECT bookings.departure_id,
                count(guests.cancelled_at) AS cancelled,
                count(guests.arrived_at) AS arrived,
                count(guests.no_show_at) AS no_shows
         FROM guests JOIN bookings ON bookings.id = guests.booking_id
         WHERE bookings.departure_id IN ({...departure_ids})
         GROUP BY bookings.departure_id"
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| {
            Ok((
                row.try_get::<i64>("departure_id")?.try_into()?,
                Outcome {
                    cancelled: row.try_get("cancelled")?,
                    arrived: row.try_get("arrived")?,
                    no_shows: row.try_get("no_shows")?,
                },
            ))
        })
        .collect()
}

/// Where the confirmed guests came from, with the busiest source first.
async fn sources(departure_ids: &[u64]) -> laravel::Result<Vec<SourceRow>> {
    if departure_ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = db::query!(
        "SELECT bookings.source, count(DISTINCT bookings.id) AS bookings, count(*) AS guests
         FROM guests JOIN bookings ON bookings.id = guests.booking_id
         WHERE bookings.departure_id IN ({...departure_ids})
           AND guests.confirmed_at IS NOT NULL
           AND guests.cancelled_at IS NULL
         GROUP BY bookings.source
         ORDER BY guests DESC, bookings.source"
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| {
            Ok(SourceRow {
                source: row.try_get("source")?,
                bookings: row.try_get("bookings")?,
                guests: row.try_get("guests")?,
            })
        })
        .collect()
}

/// Confirmed guests that each agent sent, through a booking of their own or a code.
async fn agents(departure_ids: &[u64]) -> laravel::Result<Vec<AgentRow>> {
    if departure_ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = db::query!(
        "SELECT users.name, count(*) AS bookings, sum(sent.guests)::bigint AS guests, sum(sent.points)::bigint AS points
         FROM (
             SELECT coalesce(bookings.agent_id, affiliate_codes.agent_id) AS agent_id,
                    coalesce(bookings.agent_points, 0) AS points,
                    (SELECT count(*) FROM guests
                     WHERE guests.booking_id = bookings.id
                       AND guests.confirmed_at IS NOT NULL
                       AND guests.cancelled_at IS NULL) AS guests
             FROM bookings LEFT JOIN affiliate_codes ON affiliate_codes.id = bookings.affiliate_code_id
             WHERE bookings.departure_id IN ({...departure_ids})
         ) sent JOIN users ON users.id = sent.agent_id
         WHERE sent.guests > 0
         GROUP BY users.id, users.name
         ORDER BY guests DESC, users.name, users.id"
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| {
            Ok(AgentRow {
                name: row.try_get("name")?,
                bookings: row.try_get("bookings")?,
                guests: row.try_get("guests")?,
                points: row.try_get("points")?,
            })
        })
        .collect()
}
