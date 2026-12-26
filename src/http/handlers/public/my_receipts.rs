use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::invoices;
use crate::actions::payments::Money;
use crate::http::handlers;
use crate::http::handlers::public::my_bookings;
use crate::models::{Booking, Departure, Guest, PaymentKind, PaymentStatus};
use crate::{philippine_time, tenancy};

/// One line of what was sold. The lines add up to what the guests owe.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Line {
    pub kind: LineKind,
    /// The name of the price or of the extra.
    pub name: Option<String>,
    pub count: i64,
    pub amount_centavos: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Guest,
    Extra,
    Discount,
    CancellationFee,
    NoShow,
}

/// What was booked and paid, from a link. It always shows how the booking is now, and is no invoice (BR-21a).
pub async fn show(Params((_, id)): Params<(String, u64)>) -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    laravel::abort_unless(company.gives_receipts, 404)?;
    let booking = Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(Booking::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;
    let mut payments: Vec<_> = booking
        .payments
        .iter()
        .filter(|payment| payment.status == PaymentStatus::Accepted)
        .collect();
    payments.sort_by_key(|payment| (payment.paid_on, payment.id));
    let payments: Vec<Value> = payments
        .iter()
        .map(|payment| {
            json!({
                "id": payment.id,
                "is_refund": payment.kind == PaymentKind::Refund,
                "paid_on": payment.paid_on,
                "way": payment.way,
                "reference": payment.reference,
                "amount_centavos": payment.amount_centavos,
            })
        })
        .collect();
    let invoices = if company.invoices_since.is_some() {
        invoices::of_booking(booking.id).await?
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "public/Receipt",
        props! {
            "seller" => json!({
                "name": company.tax_name,
                "tax_number": company.tax_number,
                "address": company.tax_address,
                "is_vat_registered": company.is_vat_registered,
            }),
            "reference" => &booking.reference,
            "guest" => booking.guests.iter().find(|guest| guest.is_lead).and_then(Guest::name),
            "buyer" => invoices::buyer_of(&booking).as_ref().map(handlers::invoices::shown),
            "trip" => my_bookings::trip(&booking.departure),
            "lines" => lines(&booking)?,
            "payments" => payments,
            "invoices" => invoices.iter().map(|invoice| &invoice.number).collect::<Vec<_>>(),
            "money" => Money::of(&booking)?,
            "today" => philippine_time::today()?,
        },
    ))
}

/// What the guests owe, line by line. Needs the guests and the departure.
pub fn lines(booking: &Booking) -> laravel::Result<Vec<Line>> {
    let departs_on = booking.departure.departs_on;
    let mut lines: Vec<Line> = Vec::new();
    let mut discount = 0;
    let mut add = |kind: LineKind, name: Option<&str>, amount: i64| {
        if amount == 0 && kind != LineKind::Guest {
            return;
        }

        match lines
            .iter_mut()
            .find(|line| line.kind == kind && line.name.as_deref() == name)
        {
            Some(line) => {
                line.count += 1;
                line.amount_centavos += amount;
            }
            None => lines.push(Line {
                kind,
                name: name.map(str::to_owned),
                count: 1,
                amount_centavos: amount,
            }),
        }
    };

    let mut guests: Vec<&Guest> = booking.guests.iter().collect();
    guests.sort_by_key(|guest| (!guest.is_lead, guest.id));

    for guest in guests {
        if guest.cancelled_at.is_some() {
            add(LineKind::CancellationFee, None, booking.owed_by(guest, departs_on)?);
        } else if guest.no_show_at.is_some() {
            add(LineKind::NoShow, None, booking.owed_by(guest, departs_on)?);
        } else {
            add(LineKind::Guest, guest.rate_name.as_deref(), guest.price_centavos);
            discount += booking.discount_on(guest.price_centavos);

            for extra in guest.extras.iter() {
                add(LineKind::Extra, Some(&extra.name), extra.price_centavos);
            }
        }
    }

    add(LineKind::Discount, None, -discount);
    // Guests first, then what they added, and what comes off last...
    lines.sort_by_key(|line| line.kind as u8);

    Ok(lines)
}
