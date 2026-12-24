use laravel::db;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::payments::Money;
use crate::csv;
use crate::http::handlers::reports::{Period, amount};
use crate::models::{Booking, Departure, Guest, Payment, PaymentKind, PaymentStatus, SeatState};
use crate::philippine_time;

/// How many bookings with money left the page lists. The total counts all of them.
const LISTED: usize = 50;

#[derive(Default, Serialize)]
struct Sums {
    received_centavos: i64,
    returned_centavos: i64,
}

#[derive(PartialEq, Eq)]
enum Name {
    Way,
    Package,
}

#[derive(Serialize)]
struct Part {
    name: String,
    payments: i64,
    received_centavos: i64,
    returned_centavos: i64,
}

#[derive(Serialize)]
struct Owing {
    id: u64,
    reference: String,
    lead_guest: Option<String>,
    package: String,
    departs_on: Date,
    due_on: Date,
    left_centavos: i64,
}

/// What came in and went out, by the day of the payment, and what guests still have to pay today.
pub async fn show(Query(period): Query<Period>) -> laravel::Result<Page> {
    let (from, to) = period.days()?;
    let ways = parts(Name::Way, from, to).await?;
    let sum = |parts: &[Part]| Sums {
        received_centavos: parts.iter().map(|part| part.received_centavos).sum(),
        returned_centavos: parts.iter().map(|part| part.returned_centavos).sum(),
    };
    // As many days, right before these...
    let days = from.until(to)?.get_days() + 1;
    let before = parts(
        Name::Way,
        from.saturating_sub(days.days()),
        from.saturating_sub(1.day()),
    )
    .await?;
    let owing = owing().await?;

    Ok(inertia::render(
        "reports/Money",
        props! {
            "from" => from,
            "to" => to,
            "today" => philippine_time::today()?,
            "days" => days,
            "sums" => sum(&ways),
            "before" => sum(&before),
            "ways" => ways,
            "packages" => parts(Name::Package, from, to).await?,
            "left_centavos" => owing.iter().map(|row| row.left_centavos).sum::<i64>(),
            "owing_count" => owing.len(),
            "owing" => owing.into_iter().take(LISTED).collect::<Vec<_>>(),
        },
    ))
}

/// Every payment and refund of the period, a line each, for whoever keeps the books.
pub async fn export(Query(period): Query<Period>) -> laravel::Result<Download> {
    let (from, to) = period.days()?;
    let payments = Payment::query()
        .with(Payment::booking.with(Booking::departure.with(Departure::tour_package)))
        .filter(Payment::status.eq(PaymentStatus::Accepted) & Payment::paid_on.between(from, to))
        .order_by(Payment::paid_on.asc())
        .order_by(Payment::id.asc())
        .get()
        .await?;
    let mut file = csv::row([
        "Day",
        "Booking",
        "Package",
        "Trip leaves",
        "Paid by",
        "Receipt number",
        "Received (PHP)",
        "Given back (PHP)",
        "Added by",
    ]);

    for payment in &payments {
        let departure = &payment.booking.departure;
        let (received, returned) = match payment.kind {
            PaymentKind::Payment => (payment.amount_centavos, 0),
            PaymentKind::Refund => (0, payment.amount_centavos),
        };
        file.push_str(&csv::row([
            payment.paid_on.to_string().as_str(),
            &payment.booking.reference,
            &departure.tour_package.title,
            &departure.departs_on.to_string(),
            &payment.way,
            payment.reference.as_deref().unwrap_or_default(),
            &amount(received),
            &amount(returned),
            payment.added_by.as_deref().unwrap_or("The guest"),
        ]));
    }

    Ok(csv::download(format!("money-{from}-to-{to}.csv"), &file))
}

/// Accepted money, added up by name, with the largest first.
async fn parts(name: Name, from: Date, to: Date) -> laravel::Result<Vec<Part>> {
    let by_package = name == Name::Package;
    let rows = db::query!(
        "SELECT CASE WHEN {by_package} THEN tour_packages.title ELSE payments.way END AS name,
                count(*) AS payments,
                coalesce(sum(payments.amount_centavos) FILTER (WHERE payments.kind = 'payment'), 0)::bigint AS received,
                coalesce(sum(payments.amount_centavos) FILTER (WHERE payments.kind = 'refund'), 0)::bigint AS returned
         FROM payments
         JOIN bookings ON bookings.id = payments.booking_id
         JOIN departures ON departures.id = bookings.departure_id
         JOIN tour_packages ON tour_packages.id = departures.tour_package_id
         WHERE payments.status = 'accepted' AND payments.paid_on BETWEEN {from} AND {to}
         GROUP BY 1
         ORDER BY received DESC, name"
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| {
            Ok(Part {
                name: row.try_get("name")?,
                payments: row.try_get("payments")?,
                received_centavos: row.try_get("received")?,
                returned_centavos: row.try_get("returned")?,
            })
        })
        .collect()
}

/// Bookings with a seat on a coming trip and money left to pay. The trip that leaves first comes first.
async fn owing() -> laravel::Result<Vec<Owing>> {
    let today = philippine_time::today()?;
    let mut bookings = Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(
            Booking::departure.exists_where(Departure::departs_on.ge(today)) & Booking::in_state(SeatState::Confirmed),
        )
        .order_by(Booking::id.asc())
        .get()
        .await?;
    bookings.retain(|booking| !booking.departure.status.is_final());
    bookings.sort_by_key(|booking| (booking.departure.departs_on, booking.id));
    let mut rows = Vec::new();

    for booking in &bookings {
        let money = Money::of(booking)?;

        if money.left_centavos > 0 {
            rows.push(Owing {
                id: booking.id,
                reference: booking.reference.clone(),
                lead_guest: booking.guests.iter().find(|guest| guest.is_lead).and_then(Guest::name),
                package: booking.departure.tour_package.title.clone(),
                departs_on: booking.departure.departs_on,
                due_on: money.due_on,
                left_centavos: money.left_centavos,
            });
        }
    }

    Ok(rows)
}
