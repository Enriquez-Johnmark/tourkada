//! What a company needs for its books: a payment receipt for guests, whose name goes on an invoice, and the number of
//! each invoice that it made. Tourkada makes no invoice itself (D-156).

use laravel::db::{self, Condition};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::url;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::bookings::lock;
use crate::actions::payments::Money;
use crate::actions::{atomically, audit, office_alerts};
use crate::http::handlers::public;
use crate::models::{AuditAction, Booking, Invoice, PaymentStatus, SeatState, User};
use crate::{philippine_time, tenancy};

/// Who bought the trip, as the invoice should name them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buyer {
    pub name: String,
    pub address: String,
    pub tax_number: Option<String>,
}

pub struct NewInvoice {
    pub number: String,
    pub issued_on: Date,
    pub amount_centavos: i64,
}

/// The address of a booking's payment receipt. Nothing while the company gives none, or before any money moved. Needs
/// the payments.
pub async fn receipt_link(booking: &Booking) -> laravel::Result<Option<String>> {
    let company = tenancy::company().await?;
    let has_money = booking
        .payments
        .iter()
        .any(|payment| payment.status == PaymentStatus::Accepted);

    if !company.gives_receipts || !has_money {
        return Ok(None);
    }

    Ok(Some(url::signed_route(
        public::my_receipts::show,
        (company.slug, booking.id),
    )?))
}

/// Whether the company writes the numbers of its invoices down here.
pub async fn are_kept() -> laravel::Result<bool> {
    Ok(tenancy::company().await?.invoices_since.is_some())
}

/// Whose name goes on the invoice, if someone said so.
pub fn buyer_of(booking: &Booking) -> Option<Buyer> {
    Some(Buyer {
        name: booking.invoice_name.as_deref()?.clone(),
        address: booking.invoice_address.as_deref().cloned().unwrap_or_default(),
        tax_number: booking.invoice_tax_number.as_deref().cloned(),
    })
}

/// Whether a guest can still say whose name goes on the invoice. Needs the guests, the payments, the departure and the
/// invoices.
pub async fn can_ask(booking: &Booking) -> laravel::Result<bool> {
    Ok(are_kept().await?
        && booking.invoices.is_empty()
        && booking.state() != SeatState::Expired
        && Money::of(booking)?.owed_centavos > 0)
}

/// The bookings that still need an invoice (BR-21c). None while the company keeps no invoices here.
pub async fn missing() -> laravel::Result<Condition> {
    let since = tenancy::company().await?.invoices_since;
    let today = philippine_time::today()?;

    Ok(Condition::from(db::raw!(
        "bookings.no_invoice_reason IS NULL
         AND NOT EXISTS (SELECT 1 FROM invoices WHERE invoices.booking_id = bookings.id)
         AND EXISTS (
             SELECT 1 FROM departures
             WHERE departures.id = bookings.departure_id AND CASE
                 WHEN {since}::date IS NULL THEN false
                 WHEN EXISTS (
                     SELECT 1 FROM guests
                     WHERE guests.booking_id = bookings.id AND guests.cancelled_at IS NULL
                         AND guests.confirmed_at IS NOT NULL AND guests.no_show_override_reason IS NULL
                         AND guests.price_centavos > 0
                 ) THEN departures.status NOT IN ('cancelled', 'moved') AND (
                     bookings.invoice_asked_at IS NOT NULL OR departures.departs_on BETWEEN {since} AND {today}
                 )
                 ELSE departures.departs_on >= {since} AND EXISTS (
                     SELECT 1 FROM guests
                     WHERE guests.booking_id = bookings.id AND guests.cancellation_fee_centavos > 0
                 )
             END
         )"
    )))
}

pub async fn to_write() -> laravel::Result<u64> {
    if !are_kept().await? {
        return Ok(0);
    }

    Ok(Booking::query().filter(missing().await?).count().await?.try_into()?)
}

/// Say whose name goes on the invoice, or that it's for the lead guest again. Nobody as the actor means the guest.
pub async fn change_buyer(actor: Option<&User>, booking_id: u64, buyer: Option<Buyer>) -> laravel::Result<()> {
    atomically(async || {
        refuse_when_off().await?;
        let (departure, mut booking) = lock(booking_id).await?;

        if actor.is_none() && of_booking(booking_id).await?.first().is_some() {
            invalid!(status => "Your invoice is written already. Contact us to change it.");
        }

        if buyer_of(&booking) == buyer {
            return Ok(());
        }

        update!(booking {
            invoice_name: buyer.as_ref().map(|buyer| buyer.name.clone()),
            invoice_address: buyer.as_ref().map(|buyer| buyer.address.clone()),
            invoice_tax_number: buyer.as_ref().and_then(|buyer| buyer.tax_number.clone()),
            invoice_asked_at: buyer.as_ref().map(|_| laravel::now()),
            // Whoever gives a name wants an invoice after all...
            no_invoice_reason: booking.no_invoice_reason.clone().filter(|_| buyer.is_none()),
            // Someone typed new details, so there is something to delete again...
            guest_details_deleted_at: None::<Timestamp>,
        })
        .await?;
        audit::changed(
            actor,
            AuditAction::BookingUpdated,
            &booking,
            None,
            json!({ "details_changed": ["invoice_details"] }),
        )
        .await?;

        if actor.is_none() && buyer.is_some() {
            office_alerts::send(
                &booking,
                &departure,
                &format!("Booking {} asks for an invoice", booking.reference),
                "The guests said whose name goes on it. Write the invoice in your booklet or program, then add its \
                 number to the booking.",
            )
            .await?;
        }

        Ok(())
    })
    .await
}

/// Write down an invoice that the company made. A number belongs to one booking (BR-21b).
pub async fn add(actor: &User, booking_id: u64, new: NewInvoice) -> laravel::Result<()> {
    atomically(async || {
        refuse_when_off().await?;
        let (_, mut booking) = lock(booking_id).await?;

        if new.issued_on > philippine_time::today()? {
            invalid!(issued_on => "This day hasn't come yet.");
        }

        let number_key = key(&new.number);
        // Whoever comes second with the same number waits here, and then reads that it's used...
        db::query!(
            "SELECT pg_advisory_xact_lock(hashtextextended(current_company_id() || ':invoice:' || {number_key}, 0))"
        )
        .statement()
        .await?;
        let used = Invoice::query()
            .with(Invoice::booking)
            .filter(Invoice::number_key.eq(&number_key))
            .first()
            .await?;

        if let Some(used) = used {
            invalid!(number => format!(
                "Invoice {} is already on booking {}. Check the number.",
                used.number, used.booking.reference
            ));
        }

        let invoice = create!(Invoice {
            booking_id: booking.id,
            number: new.number,
            number_key: number_key,
            issued_on: new.issued_on,
            amount_centavos: new.amount_centavos,
            added_by: actor.name.as_str(),
        })
        .await?;
        update!(booking {
            no_invoice_reason: None::<String>
        })
        .await?;
        audit::changed(Some(actor), AuditAction::InvoiceAdded, &booking, None, line(&invoice)).await
    })
    .await
}

/// Take a number off again, because someone typed it wrong. The invoice itself stays in the company's books.
pub async fn remove(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let booking_id = Invoice::find(id).await?.or_abort(404)?.booking_id;
        let (_, booking) = lock(booking_id).await?;
        let invoice = Invoice::find(id).await?.or_abort(404)?;
        audit::changed(
            Some(actor),
            AuditAction::InvoiceRemoved,
            &booking,
            Some(line(&invoice)),
            json!({}),
        )
        .await?;

        invoice.delete().await
    })
    .await
}

/// Take a booking off the list without an invoice of its own, or put it back on.
pub async fn excuse(actor: &User, booking_id: u64, reason: Option<&str>) -> laravel::Result<()> {
    atomically(async || {
        refuse_when_off().await?;
        let (_, mut booking) = lock(booking_id).await?;

        if reason.is_some() && of_booking(booking_id).await?.first().is_some() {
            invalid!(status => "This booking has an invoice already.");
        }

        let before = json!({ "reason": booking.no_invoice_reason });
        update!(booking {
            no_invoice_reason: reason
        })
        .await?;
        let action = match reason {
            Some(_) => AuditAction::InvoiceNotNeeded,
            None => AuditAction::InvoiceNeeded,
        };
        audit::changed(Some(actor), action, &booking, Some(before), json!({ "reason": reason })).await
    })
    .await
}

/// The invoices of a booking, the oldest first.
pub async fn of_booking(booking_id: u64) -> laravel::Result<Vec<Invoice>> {
    Invoice::query()
        .filter(Invoice::booking_id.eq(booking_id))
        .order_by(Invoice::issued_on.asc())
        .order_by(Invoice::id.asc())
        .get()
        .await
}

/// A number as someone may type it, with spaces or small letters.
pub fn key(number: &str) -> String {
    number.split_whitespace().collect::<String>().to_uppercase()
}

async fn refuse_when_off() -> laravel::Result<()> {
    laravel::abort_unless(are_kept().await?, 404)
}

fn line(invoice: &Invoice) -> serde_json::Value {
    json!({
        "number": invoice.number,
        "issued_on": invoice.issued_on,
        "amount_centavos": invoice.amount_centavos,
    })
}
