use laravel::context;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::url;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::payments::{self, Money, NewPayment};
use crate::actions::{audit, gift_vouchers, online_payments};
use crate::http::handlers::payment_ways;
use crate::http::handlers::public::{my_bookings, my_online_payments, my_voucher_uses};
use crate::models::{Booking, Departure, PaymentKind, SeatState};
use crate::{connection, gateways, philippine_time};

#[laravel::input]
#[validate(anyone)]
pub struct MyPaymentForm {
    #[validate(required, max_length(60), label = "way")]
    way: String,
    #[validate(required, min_value(100), max_value(10_000_000_000), label = "amount")]
    amount_centavos: i64,
    #[validate(required, label = "day")]
    paid_on: Date,
    #[validate(max_length(60), label = "receipt number")]
    reference: Option<String>,
    #[validate(mimes("jpg", "png", "webp"), max_kilobytes(10240), label = "picture")]
    proof: Option<UploadedFile>,
}

/// What to pay for a booking and how, from a link in its emails. It names no guests.
pub async fn show(Params((company, id)): Params<(String, u64)>, request: Request) -> laravel::Result<Page> {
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
    let mut lines: Vec<_> = booking.payments.iter().collect();
    lines.sort_by_key(|payment| std::cmp::Reverse(payment.id));
    let lines: Vec<Value> = lines
        .into_iter()
        .map(|payment| {
            json!({
                "id": payment.id,
                "is_refund": payment.kind == PaymentKind::Refund,
                "status": payment.status,
                "way": payment.way,
                "amount_centavos": payment.amount_centavos,
                "paid_on": payment.paid_on,
                "refusal_reason": payment.refusal_reason,
            })
        })
        .collect();
    let now = laravel::now().timestamp();
    let state = booking.state();
    let ways = if state == SeatState::Cancelled {
        Vec::new()
    } else {
        payments::ways().await?
    };

    let has_seats = !matches!(state, SeatState::Cancelled | SeatState::Expired);
    let online = if has_seats {
        online(url::signed_route(my_online_payments::store, (company.as_str(), id))?).await?
    } else {
        None
    };
    let voucher_action = if has_seats && gift_vouchers::are_in_use().await? {
        Some(url::signed_route(my_voucher_uses::store, (company, id))?)
    } else {
        None
    };

    Ok(inertia::render(
        "public/Pay",
        props! {
            "action" => request.full_url(),
            "reference" => &booking.reference,
            "state" => state,
            "held_until" => booking
                .guests
                .iter()
                .filter(|guest| guest.state_at(now) == SeatState::Held)
                .filter_map(|guest| guest.held_until)
                .min(),
            "trip" => my_bookings::trip(&booking.departure),
            "money" => Money::of(&booking)?,
            "payments" => lines,
            "online" => online,
            "voucher_action" => voucher_action,
            "ways" => ways.iter().map(payment_ways::shown).collect::<Vec<Value>>(),
            "today" => philippine_time::today()?,
        },
    ))
}

/// How to pay at the company's provider, for a page that posts to this address. Nothing while it takes none.
pub async fn online(action: String) -> laravel::Result<Option<Value>> {
    Ok(online_payments::live().await?.map(|account| {
        json!({
            "action": action,
            "provider": account.provider.name(),
            "methods": gateways::METHODS
                .iter()
                .filter(|(id, _)| account.methods.iter().any(|method| method == id))
                .map(|(_, name)| *name)
                .collect::<Vec<&str>>(),
            "least_centavos": online_payments::LEAST_CENTAVOS,
        })
    }))
}

pub async fn store(
    Params((_, id)): Params<(String, u64)>,
    input: ValidRequest<MyPaymentForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    for (key, limit) in [
        (format!("payments:{id}"), Limit::per(10, 1.hour())),
        (
            format!("payments:{}", connection::of(&request)),
            Limit::per(20, 1.hour()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(status => "There were too many tries. Wait a while, then try again.");
        }
    }

    let proof = payment_ways::photo("proof", form.proof.as_ref()).await?;
    context::add_hidden(audit::CUSTOMER, true);
    payments::send(
        id,
        NewPayment {
            way: form.way,
            amount_centavos: form.amount_centavos,
            paid_on: form.paid_on,
            reference: form.reference,
            proof,
        },
    )
    .await?;
    inertia::flash("toast", "Thank you! We check it and email you.")?;

    Ok(Redirect::to(request.full_url()))
}
