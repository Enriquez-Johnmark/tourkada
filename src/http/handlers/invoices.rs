use std::collections::HashMap;

use laravel::db::{self, Builder};
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::invoices::{self, NewInvoice};
use crate::actions::payments::Money;
use crate::csv;
use crate::http::handlers::reports::{Period, amount};
use crate::models::{Booking, Departure, Guest, Invoice, PortalPolicy, User};
use crate::philippine_time;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Show {
    /// Bookings that still need one.
    #[default]
    Missing,
    Written,
}

#[laravel::query]
pub struct InvoiceFilters {
    #[default]
    show: Show,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct InvoiceForm {
    #[validate(required, max_length(40), label = "invoice number")]
    number: String,
    #[validate(required, label = "day")]
    issued_on: Date,
    #[validate(required, min_value(1), max_value(10_000_000_000), label = "amount")]
    amount_centavos: i64,
}

/// The bookings that still need an invoice, or the invoices of a period.
pub async fn index(Query(filters): Query<InvoiceFilters>, Query(period): Query<Period>) -> laravel::Result<Page> {
    laravel::abort_unless(invoices::are_kept().await?, 404)?;

    match filters.show {
        Show::Missing => missing().await,
        Show::Written => written(period).await,
    }
}

async fn missing() -> laravel::Result<Page> {
    let page = Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(invoices::missing().await?)
        // Whoever asked waits for an answer...
        .order_by(db::raw!("invoice_asked_at IS NULL").asc())
        .order_by(Booking::invoice_asked_at.asc())
        .order_by(db::raw!("(SELECT departs_on FROM departures WHERE departures.id = bookings.departure_id)").asc())
        .order_by(Booking::id.asc())
        .paginate(25)
        .await?
        .with_query_string();
    let owed = page
        .items()
        .iter()
        .map(|booking| Ok((booking.id, Money::of(booking)?.owed_centavos)))
        .collect::<laravel::Result<HashMap<u64, i64>>>()?;
    let rows = page.map(|booking| {
        let mut row = about(&booking);
        row["asked_at"] = json!(booking.invoice_asked_at);
        row["owed_centavos"] = json!(owed.get(&booking.id));

        row
    });

    Ok(inertia::render(
        "invoices/Index",
        props! { "show" => Show::Missing, "bookings" => rows, "waiting" => invoices::to_write().await? },
    ))
}

async fn written(period: Period) -> laravel::Result<Page> {
    let (from, to) = period.days()?;
    let page = of_period(from, to).paginate(50).await?.with_query_string();
    let sums = db::query!(
        "SELECT count(*) AS invoices, coalesce(sum(amount_centavos), 0)::bigint AS amount
         FROM invoices WHERE issued_on BETWEEN {from} AND {to}"
    )
    .select()
    .await?;
    let sums = sums.first().or_abort(500)?;

    Ok(inertia::render(
        "invoices/Index",
        props! {
            "show" => Show::Written,
            "from" => from,
            "to" => to,
            "today" => philippine_time::today()?,
            "count" => sums.try_get::<i64>("invoices")?,
            "sum_centavos" => sums.try_get::<i64>("amount")?,
            "invoices" => page.map(|invoice| {
                let mut row = json!(invoice.without_relations());
                row["booking"] = about(&invoice.booking);

                row
            }),
            "waiting" => invoices::to_write().await?,
        },
    ))
}

/// The invoices of the period, a line each, for whoever keeps the books.
pub async fn export(Query(period): Query<Period>) -> laravel::Result<Download> {
    laravel::abort_unless(invoices::are_kept().await?, 404)?;
    let (from, to) = period.days()?;
    let mut file = csv::row([
        "Day",
        "Invoice number",
        "Booking",
        "Package",
        "Trip leaves",
        "Billed to",
        "TIN",
        "Address",
        "Amount (PHP)",
        "Added by",
    ]);

    for invoice in of_period(from, to).get().await? {
        let booking = &invoice.booking;
        let buyer = invoices::buyer_of(booking);
        let name = buyer
            .as_ref()
            .map(|buyer| buyer.name.clone())
            .or_else(|| lead_of(booking));
        file.push_str(&csv::row([
            invoice.issued_on.to_string(),
            invoice.number.clone(),
            booking.reference.clone(),
            booking.departure.tour_package.title.clone(),
            booking.departure.departs_on.to_string(),
            name.unwrap_or_default(),
            buyer
                .as_ref()
                .and_then(|buyer| buyer.tax_number.clone())
                .unwrap_or_default(),
            buyer.map(|buyer| buyer.address).unwrap_or_default(),
            amount(invoice.amount_centavos),
            invoice.added_by.clone(),
        ]));
    }

    Ok(csv::download(format!("invoices-{from}-to-{to}.csv"), &file))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<InvoiceForm>,
) -> laravel::Result<Redirect> {
    let new = NewInvoice {
        number: form.number,
        issued_on: form.issued_on,
        amount_centavos: form.amount_centavos,
    };
    invoices::add(&actor, booking.id, new).await?;
    inertia::flash("toast", "Invoice added.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, invoice: Invoice) -> laravel::Result<Redirect> {
    invoices::remove(&actor, invoice.id).await?;
    inertia::flash("toast", "Invoice taken off this booking.")?;

    Ok(Redirect::back())
}

/// What the page of a booking says about its invoice. Nothing while the company keeps none here. Needs the guests, the
/// payments and the departure.
pub async fn of_booking(booking: &Booking) -> laravel::Result<Option<Value>> {
    if !invoices::are_kept().await? {
        return Ok(None);
    }

    let buyer = invoices::buyer_of(booking);

    Ok(Some(json!({
        "buyer": buyer.as_ref().map(shown),
        "asked_at": booking.invoice_asked_at,
        "lines": invoices::of_booking(booking.id).await?,
        "no_invoice_reason": booking.no_invoice_reason,
        "owed_centavos": Money::of(booking)?.owed_centavos,
        "today": philippine_time::today()?,
    })))
}

pub fn shown(buyer: &invoices::Buyer) -> Value {
    json!({ "name": buyer.name, "address": buyer.address, "tax_number": buyer.tax_number })
}

fn of_period(from: Date, to: Date) -> Builder<Invoice> {
    Invoice::query()
        .with(Invoice::booking.with((Booking::guests, Booking::departure.with(Departure::tour_package))))
        .filter(Invoice::issued_on.between(from, to))
        .order_by(Invoice::issued_on.asc())
        .order_by(Invoice::id.asc())
}

/// Needs the guests, the departure and its package.
fn about(booking: &Booking) -> Value {
    json!({
        "id": booking.id,
        "reference": booking.reference,
        "lead_guest": lead_of(booking),
        "billed_to": invoices::buyer_of(booking).map(|buyer| buyer.name),
        "package": booking.departure.tour_package.title,
        "departs_on": booking.departure.departs_on,
    })
}

fn lead_of(booking: &Booking) -> Option<String> {
    booking.guests.iter().find(|guest| guest.is_lead).and_then(Guest::name)
}
