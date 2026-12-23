//! How often the pages of the booking site are opened. It counts and never says who: no cookie, no address and no
//! moment are kept, only one number for each package and day.

use laravel::db;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::User;
use crate::philippine_time;
use crate::tenancy::{self, Tenant};

/// Words in the names of programs that read pages by themselves, such as search engines and link previews.
const PROGRAMS: [&str; 9] = [
    "bot",
    "crawl",
    "spider",
    "slurp",
    "preview",
    "facebookexternalhit",
    "whatsapp",
    "curl",
    "monitor",
];

#[derive(Clone, Copy)]
pub enum Step {
    /// The page of a package.
    Opened,
    /// The page to book one of its dates.
    Started,
}

/// Count one visit once the page is ready. It never keeps a page from opening.
pub async fn count(request: &Request, package_id: u64, step: Step) -> laravel::Result<()> {
    if !is_a_visit(request) || request.user::<User>().await?.is_some() {
        return Ok(());
    }

    let company = tenancy::company().await?.id;
    let day = philippine_time::today()?;
    let (opened, started) = match step {
        Step::Opened => (1, 0),
        Step::Started => (0, 1),
    };

    // After the page's own work, so visitors of a busy trip don't wait for each other...
    db::after_commit(async move || {
        let counted = tenancy::within(Tenant::Company(company), async || {
            db::query!(
                "INSERT INTO visits (tour_package_id, day, opened, started)
                 VALUES ({package_id}, {day}, {opened}, {started})
                 ON CONFLICT (company_id, tour_package_id, day) DO UPDATE
                 SET opened = visits.opened + excluded.opened, started = visits.started + excluded.started"
            )
            .statement()
            .await
        })
        .await;

        if let Err(error) = counted {
            laravel::report(error);
        }

        Ok(())
    })
    .await
}

/// Someone opened the page, rather than a program, or a page that asks for a part of itself.
fn is_a_visit(request: &Request) -> bool {
    let header = |name: &str| request.header(name).unwrap_or_default().to_lowercase();
    let browser = header("user-agent");

    !browser.is_empty()
        && !PROGRAMS.iter().any(|program| browser.contains(program))
        && header("x-inertia-partial-data").is_empty()
        && !header("purpose").contains("prefetch")
        && !header("sec-purpose").contains("prefetch")
}

#[derive(Serialize)]
pub struct Interest {
    title: String,
    opened: i64,
    started: i64,
    /// Bookings that guests made themselves.
    booked: i64,
}

/// What happened on the booking site on these days, with the most opened package first.
pub async fn between(from: Date, to: Date) -> laravel::Result<Vec<Interest>> {
    let start = philippine_time::moment(from, "00:00")?;
    let end = philippine_time::moment(to.saturating_add(1.day()), "00:00")?;
    let rows = db::query!(
        "SELECT tour_packages.title,
                coalesce(seen.opened, 0)::bigint AS opened,
                coalesce(seen.started, 0)::bigint AS started,
                coalesce(made.booked, 0)::bigint AS booked
         FROM tour_packages
         LEFT JOIN (
             SELECT tour_package_id, sum(opened) AS opened, sum(started) AS started
             FROM visits WHERE day BETWEEN {from} AND {to}
             GROUP BY tour_package_id
         ) seen ON seen.tour_package_id = tour_packages.id
         LEFT JOIN (
             SELECT departures.tour_package_id, count(*) AS booked
             FROM bookings JOIN departures ON departures.id = bookings.departure_id
             WHERE bookings.source = 'website' AND NOT departures.is_private
               AND bookings.created_at >= {start} AND bookings.created_at < {end}
             GROUP BY departures.tour_package_id
         ) made ON made.tour_package_id = tour_packages.id
         WHERE seen.tour_package_id IS NOT NULL OR made.tour_package_id IS NOT NULL
         ORDER BY opened DESC, booked DESC, tour_packages.title, tour_packages.id"
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| {
            Ok(Interest {
                title: row.try_get("title")?,
                opened: row.try_get("opened")?,
                started: row.try_get("started")?,
                booked: row.try_get("booked")?,
            })
        })
        .collect()
}
