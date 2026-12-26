use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::actions::payments::{self, CASH, Money, NewPayment};
use crate::actions::{gift_vouchers, online_refunds, payment_matching};
use crate::http::handlers::vouchers;
use crate::models::{
    Booking, Departure, GiftVoucher, GiftVoucherStatus, Guest, Payment, PaymentStatus, PaymentWay, PortalPolicy, User,
};
use crate::{philippine_time, pictures};

/// How many checked payments the list shows below the ones to check.
const RECENT: u64 = 30;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct PaymentForm {
    #[validate(required, max_length(60), label = "way")]
    way: String,
    #[validate(required, min_value(1), max_value(10_000_000_000), label = "amount")]
    amount_centavos: i64,
    #[validate(required, label = "day")]
    paid_on: Date,
    #[validate(max_length(60), label = "receipt number")]
    reference: Option<String>,
}

impl PaymentForm {
    pub fn read(self) -> NewPayment {
        NewPayment {
            way: self.way,
            amount_centavos: self.amount_centavos,
            paid_on: self.paid_on,
            reference: self.reference,
            proof: None,
        }
    }
}

/// What to check now, and what was checked lately.
pub async fn index() -> laravel::Result<Page> {
    let recent = Payment::query()
        .with(Payment::booking.with((Booking::guests, Booking::departure.with(Departure::tour_package))))
        .filter(Payment::status.ne(PaymentStatus::Waiting))
        .order_by(Payment::updated_at.desc())
        .order_by(Payment::id.desc())
        .limit(RECENT)
        .get()
        .await?;
    let row = |payment: &Payment| {
        let booking = &payment.booking;
        let lead = booking.guests.iter().find(|guest| guest.is_lead);
        let mut row = shown(payment);
        row["booking"] = json!({
            "id": booking.id,
            "reference": booking.reference,
            "lead_guest": lead.and_then(Guest::name),
            "package": booking.departure.tour_package.title,
            "departs_on": booking.departure.departs_on,
        });

        row
    };

    Ok(inertia::render(
        "payments/Index",
        props! {
            "vouchers" => GiftVoucher::query()
                .filter(GiftVoucher::status.eq(GiftVoucherStatus::Waiting))
                .order_by(GiftVoucher::id.asc())
                .get()
                .await?
                .iter()
                .map(vouchers::shown)
                .collect::<Vec<Value>>(),
            "waiting" => payments::waiting().await?.iter().map(row).collect::<Vec<Value>>(),
            "recent" => recent.iter().map(row).collect::<Vec<Value>>(),
            "has_ways" => payments::takes().await?,
            "takes_online" => payment_matching::is_needed().await?,
            "to_match" => payment_matching::to_do().await?,
        },
    ))
}

/// Money that the office has already, such as cash.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<PaymentForm>,
) -> laravel::Result<Redirect> {
    let has_seats = payments::record(&actor, booking.id, form.read()).await?;
    tell_seats("Payment added.", has_seats)?;

    Ok(Redirect::back())
}

/// The guest's picture of the receipt. The page never tells the name of its file, because other pictures are open to
/// everyone who knows theirs.
pub async fn show(payment: Payment) -> laravel::Result<Response> {
    let file = payment
        .proof
        .as_ref()
        .and_then(|proof| proof.files().pop())
        .or_abort(404)?;

    Ok(storage::response(&pictures::path(&file).await?)?
        .into_response()
        .with_header("cache-control", "private, no-store"))
}

/// Say what the money did to the booking.
pub fn tell_seats(done: &str, has_seats: bool) -> laravel::Result<()> {
    inertia::flash(
        "toast",
        if has_seats {
            done.to_owned()
        } else {
            format!(
                "{done} But the seats went to someone else, so the booking isn't confirmed. Offer another date, or \
                 give the money back."
            )
        },
    )
}

/// What the booking's page needs about its money. Needs the guests, the departure and the payments.
pub async fn of_booking(booking: &Booking) -> laravel::Result<Value> {
    let mut lines: Vec<&Payment> = booking.payments.iter().collect();
    lines.sort_by_key(|payment| (payment.status != PaymentStatus::Waiting, std::cmp::Reverse(payment.id)));
    let ways = PaymentWay::query().order_by(PaymentWay::id.asc()).get().await?;
    let names: Vec<String> = [CASH.to_owned()]
        .into_iter()
        .chain(ways.iter().map(|way| way.name.clone()))
        .chain(payments::online_ways().await?)
        .collect();

    Ok(json!({
        "money": Money::of(booking)?,
        "downpayment_centavos": booking.downpayment(),
        "lines": lines.into_iter().map(shown).collect::<Vec<_>>(),
        "ways": names,
        "link": payments::link(booking).await?,
        "today": philippine_time::today()?,
        "online_refund": online_refunds::most(booking).await?.map(|(most, name)| json!({
            "most_centavos": most,
            "provider": name,
        })),
        "takes_vouchers": gift_vouchers::are_in_use().await?,
        "voucher_refund_centavos": payments::paid_by_vouchers(booking).values().sum::<i64>(),
        "refund_centavos": payments::refundable(booking).await?,
        "is_off": payment_matching::is_off(booking.id).await?,
        "leaving": online_refunds::to_show(booking).await?,
    }))
}

pub fn shown(payment: &Payment) -> Value {
    let mut line = json!(payment.without_relations());
    line["has_proof"] = payment.proof.is_some().into();

    line
}
