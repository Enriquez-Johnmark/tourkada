use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::payment_matching::{self, Found};
use crate::models::{Booking, Guest, OnlinePayment, PaymentAccount, PaymentDispute, PaymentKind};

/// How many disputes the page shows, with those that ended.
const DISPUTES: u64 = 50;

/// What doesn't match with the provider, and the disputes of guests.
pub async fn index() -> laravel::Result<Page> {
    let accounts = payment_matching::accounts().await?;

    Ok(inertia::render(
        "payments/Online",
        props! {
            "is_running" => accounts.iter().any(payment_matching::is_running),
            "accounts" => accounts.iter().map(about).collect::<Vec<Value>>(),
            "differences" => payment_matching::differences().await?.iter().map(row).collect::<Vec<Value>>(),
            "disputes" => payment_matching::disputes(DISPUTES).await?.iter().map(shown).collect::<Vec<Value>>(),
        },
    ))
}

pub async fn store() -> laravel::Result<Redirect> {
    payment_matching::ask().await?;

    Ok(Redirect::back())
}

fn about(account: &PaymentAccount) -> Value {
    json!({
        "id": account.id,
        "provider": account.provider.name(),
        "matched_at": account.matched_at,
        "problem": account.match_problem,
        "hides_disputes": account.hides_disputes,
        "tells_disputes": account.provider.tells_disputes(),
    })
}

fn row(found: &Found) -> Value {
    let page = &found.page;
    let mut refunds: Vec<_> = found
        .booking
        .iter()
        .flat_map(|booking| booking.payments.iter())
        .filter(|payment| payment.kind == PaymentKind::Refund)
        .collect();
    refunds.sort_by_key(|refund| refund.id);
    let refunds: Vec<Value> = refunds
        .into_iter()
        .map(|refund| {
            json!({
                "id": refund.id,
                "way": refund.way,
                "amount_centavos": refund.amount_centavos,
                "paid_on": refund.paid_on,
            })
        })
        .collect();

    json!({
        "id": page.id,
        "provider": page.payment_account.provider.name(),
        "number": number(page),
        "amount_centavos": page.amount_centavos,
        "difference": found.difference,
        "refunds": refunds,
        "subject": subject(page, found.booking.as_ref(), found.voucher.as_ref().map(|voucher| (voucher.id, voucher.reference.as_str()))),
    })
}

/// A dispute as a list or its own page shows it. Needs its account, and its payment with the booking's guests or the
/// gift voucher.
pub fn shown(dispute: &PaymentDispute) -> Value {
    let page = &dispute.online_payment;
    let voucher = page
        .gift_voucher
        .as_ref()
        .map(|voucher| (voucher.id, voucher.reference.as_str()));
    let mut row = json!(dispute.without_relations());
    row["provider"] = dispute.payment_account.provider.name().into();
    row["number"] = number(page).into();
    row["subject"] = subject(page, page.booking.as_ref(), voucher);

    row
}

/// What to look for at the provider.
fn number(page: &OnlinePayment) -> &str {
    page.payment_number.as_deref().unwrap_or(&page.reference)
}

/// What was paid for, and the page about it.
fn subject(page: &OnlinePayment, booking: Option<&Booking>, voucher: Option<(u64, &str)>) -> Value {
    if let Some(booking) = booking {
        let lead = booking.guests.iter().find(|guest| guest.is_lead).and_then(Guest::name);

        return json!({
            "kind": "booking",
            "reference": booking.reference,
            "name": lead,
            "href": format!("/bookings/{}", booking.id),
        });
    }

    let (id, reference) = voucher.unwrap_or((0, &page.reference));

    json!({
        "kind": "voucher",
        "reference": reference,
        "name": null,
        "href": format!("/vouchers/{id}"),
    })
}
