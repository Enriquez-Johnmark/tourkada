use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::online_matches;
use crate::models::{
    Booking, Departure, GiftVoucher, Guest, GuestEmail, GuestEmailStatus, OnlinePayment, PaymentDispute, PaymentKind,
    PaymentStatus, Waiver,
};
use crate::tenancy;

/// Everything we know that helps to answer a dispute, to print or to copy.
pub async fn show(mut payment_dispute: PaymentDispute) -> laravel::Result<Page> {
    payment_dispute
        .load((
            PaymentDispute::payment_account,
            PaymentDispute::online_payment.with((
                OnlinePayment::booking.with((
                    Booking::guests,
                    Booking::payments,
                    Booking::departure.with(Departure::tour_package),
                )),
                OnlinePayment::gift_voucher,
            )),
        ))
        .await?;
    let page = &payment_dispute.online_payment;
    let booking = match page.booking.as_ref() {
        Some(booking) => Some(of_booking(booking).await?),
        None => None,
    };

    Ok(inertia::render(
        "payments/Dispute",
        props! {
            "company" => tenancy::company().await?.name,
            "dispute" => online_matches::shown(&payment_dispute),
            "paid_centavos" => page.amount_centavos,
            "booking" => booking,
            "voucher" => page.gift_voucher.as_ref().map(of_voucher),
        },
    ))
}

async fn of_booking(booking: &Booking) -> laravel::Result<Value> {
    let emails = GuestEmail::query()
        .filter(GuestEmail::booking_id.eq(booking.id) & GuestEmail::status.eq(GuestEmailStatus::Sent))
        .order_by(GuestEmail::id.asc())
        .get()
        .await?;
    let waivers = Waiver::query()
        .with(Waiver::guest)
        .filter(Waiver::booking_id.eq(booking.id))
        .order_by(Waiver::id.asc())
        .get()
        .await?;
    let lead = booking.guests.iter().find(|guest| guest.is_lead);
    let mut guests: Vec<&Guest> = booking.guests.iter().collect();
    guests.sort_by_key(|guest| (!guest.is_lead, guest.id));
    let guests: Vec<Value> = guests
        .into_iter()
        .map(|guest| {
            json!({
                "id": guest.id,
                "name": guest.name(),
                "arrived_at": guest.arrived_at,
                "no_show_at": guest.no_show_at,
                "cancelled_at": guest.cancelled_at,
            })
        })
        .collect();
    let mut payments: Vec<_> = booking
        .payments
        .iter()
        .filter(|payment| payment.status == PaymentStatus::Accepted)
        .collect();
    payments.sort_by_key(|payment| payment.id);

    Ok(json!({
        "id": booking.id,
        "reference": booking.reference,
        "source": booking.source,
        "booked_at": booking.created_at,
        "lead_guest": lead.and_then(Guest::name),
        "email": lead.and_then(|guest| guest.email.clone()),
        "package": booking.departure.tour_package.title,
        "departs_on": booking.departure.departs_on,
        "departure_status": booking.departure.status,
        "terms_accepted_at": booking.terms_accepted_at,
        "terms": {
            "booking_terms": booking.booking_terms,
            "cancellation_policy": booking.cancellation_policy,
            "cancellation_fees": booking.cancellation_fees,
            "non_refundable_centavos": booking.non_refundable_centavos,
            "waiver": null,
        },
        "guests": guests,
        "waivers": waivers
            .iter()
            .map(|waiver| json!({
                "id": waiver.id,
                "guest": waiver.guest.name(),
                "signed_by": waiver.signed_by,
                "signed_at": waiver.signed_at,
            }))
            .collect::<Vec<Value>>(),
        "emails": emails
            .iter()
            .map(|email| json!({
                "id": email.id,
                "subject": email.subject,
                "recipient": email.recipient,
                "sent_at": email.sent_at,
            }))
            .collect::<Vec<Value>>(),
        "payments": payments
            .iter()
            .map(|payment| json!({
                "id": payment.id,
                "is_refund": payment.kind == PaymentKind::Refund,
                "way": payment.way,
                "amount_centavos": payment.amount_centavos,
                "paid_on": payment.paid_on,
                "reference": payment.reference,
            }))
            .collect::<Vec<Value>>(),
    }))
}

fn of_voucher(voucher: &GiftVoucher) -> Value {
    json!({
        "id": voucher.id,
        "reference": voucher.reference,
        "buyer_name": voucher.buyer_name,
        "buyer_email": voucher.buyer_email,
        "ordered_at": voucher.created_at,
        "paid_on": voucher.paid_on,
        "used_centavos": voucher.used_centavos,
    })
}
