use laravel::db::{self, Condition};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::actions::gift_vouchers::{self, NewVoucher};
use crate::actions::payments::{self, CASH, NewPayment};
use crate::models::{GiftVoucher, GiftVoucherStatus, Payment, PaymentWay, PortalPolicy, User};
use crate::rules::VoucherAmount;
use crate::{philippine_time, tenancy};

#[laravel::query]
pub struct VoucherFilters {
    /// A name, an email address or the number of a voucher. A code is looked up without an address, because logs keep
    /// those.
    #[default]
    search: String,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct VoucherForm {
    #[validate(required, VoucherAmount, label = "amount")]
    amount_centavos: i64,
    #[validate(max_length(80), label = "name")]
    for_name: Option<String>,
    #[validate(max_length(300))]
    message: Option<String>,
    #[validate(max_length(150), label = "name")]
    buyer_name: Option<String>,
    #[validate(email, max_length(255), label = "email address")]
    buyer_email: Option<String>,
    #[validate(required, max_length(60), label = "way")]
    way: String,
    #[validate(required, label = "day")]
    paid_on: Date,
    #[validate(max_length(60), label = "receipt number")]
    payment_number: Option<String>,
}

pub async fn index(Query(filters): Query<VoucherFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let mut query = GiftVoucher::query();

    if !search.is_empty() {
        let pattern = format!("%{}%", search.replace(['%', '_', '\\'], ""));
        query = query.filter(Condition::from(db::raw!(
            "(gift_vouchers.reference ILIKE {pattern} OR gift_vouchers.buyer_name ILIKE {pattern}
              OR gift_vouchers.buyer_email ILIKE {pattern} OR gift_vouchers.for_name ILIKE {pattern})"
        )));
    }

    let (left_centavos, in_use) = still_to_use().await?;

    Ok(inertia::render(
        "vouchers/Index",
        props! {
            "vouchers" => query
                .order_by(GiftVoucher::id.desc())
                .paginate(25)
                .await?
                .with_query_string()
                .map(|voucher| shown(&voucher)),
            "search" => search,
            "left_centavos" => left_centavos,
            "in_use" => in_use,
            "is_selling" => tenancy::company().await?.sells_gift_vouchers,
            "takes_payments" => payments::takes().await?,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "vouchers/Create",
        props! {
            "ways" => ways().await?,
            "today" => philippine_time::today()?,
        },
    ))
}

/// One that the office sells itself, with the money in hand.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<VoucherForm>,
) -> laravel::Result<Redirect> {
    let voucher = gift_vouchers::sell(
        &actor,
        NewVoucher {
            amount_centavos: form.amount_centavos,
            for_name: form.for_name,
            message: form.message,
            buyer_name: form.buyer_name,
            buyer_email: form.buyer_email,
        },
        NewPayment {
            way: form.way,
            amount_centavos: form.amount_centavos,
            paid_on: form.paid_on,
            reference: form.payment_number,
            proof: None,
        },
    )
    .await?;
    inertia::flash(
        "toast",
        if voucher.buyer_email.is_some() {
            "Sold. The buyer gets the voucher by email."
        } else {
            "Sold. Open the voucher to print it."
        },
    )?;

    Ok(redirect!(show, &voucher))
}

pub async fn show(gift_voucher: GiftVoucher) -> laravel::Result<Page> {
    let uses = Payment::query()
        .with(Payment::booking)
        .filter(Payment::gift_voucher_id.eq(gift_voucher.id))
        .order_by(Payment::id.desc())
        .get()
        .await?;
    let mut voucher = shown(&gift_voucher);
    let is_active = gift_voucher.status == GiftVoucherStatus::Active;
    voucher["code"] = json!(is_active.then(|| gift_voucher.written_code()));

    Ok(inertia::render(
        "vouchers/Show",
        props! {
            "voucher" => voucher,
            "link" => gift_vouchers::link(&gift_voucher).await?,
            "uses" => uses
                .iter()
                .map(|payment| json!({
                    "id": payment.id,
                    "kind": payment.kind,
                    "amount_centavos": payment.amount_centavos,
                    "paid_on": payment.paid_on,
                    "added_by": payment.added_by,
                    "booking": { "id": payment.booking.id, "reference": payment.booking.reference },
                }))
                .collect::<Vec<Value>>(),
            "ways" => ways().await?,
            "today" => philippine_time::today()?,
        },
    ))
}

/// Everything about a voucher that the office may read, except its code.
pub fn shown(voucher: &GiftVoucher) -> Value {
    let mut row = json!(voucher);
    row["left_centavos"] = voucher.left_centavos().into();
    row["has_proof"] = voucher.proof.is_some().into();

    row
}

/// How much guests can still pay with vouchers, and on how many of them.
pub async fn still_to_use() -> laravel::Result<(i64, i64)> {
    let row = db::query!(
        "SELECT coalesce(sum(amount_centavos - used_centavos), 0)::bigint AS left_centavos, count(*) AS vouchers
         FROM gift_vouchers WHERE status = 'active' AND used_centavos < amount_centavos"
    )
    .select()
    .await?;
    let row = row.first().or_abort(500)?;

    Ok((row.try_get("left_centavos")?, row.try_get("vouchers")?))
}

async fn ways() -> laravel::Result<Vec<String>> {
    let ways = PaymentWay::query().order_by(PaymentWay::id.asc()).get().await?;

    Ok([CASH.to_owned()]
        .into_iter()
        .chain(ways.into_iter().map(|way| way.name))
        .chain(payments::online_ways().await?)
        .collect())
}
