use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::url;
use laravel::validation::{ValidRequest, invalid};
use serde_json::Value;

use crate::actions::{gift_vouchers, payments};
use crate::http::handlers::payment_ways;
use crate::http::handlers::public::{my_gift_voucher_payments, my_payments};
use crate::models::{GiftVoucher, GiftVoucherStatus};
use crate::{connection, philippine_time, tenancy};

#[laravel::input]
#[validate(anyone)]
pub struct MyGiftVoucherForm {
    #[validate(required, max_length(60), label = "way")]
    way: String,
    #[validate(required, label = "day")]
    paid_on: Date,
    #[validate(max_length(60), label = "receipt number")]
    reference: Option<String>,
    #[validate(mimes("jpg", "png", "webp"), max_kilobytes(10240), label = "picture")]
    proof: Option<UploadedFile>,
}

/// First how to pay for a voucher, and then the voucher itself. Its code appears only once it works.
pub async fn show(Params((company, id)): Params<(String, u64)>, request: Request) -> laravel::Result<Page> {
    let voucher = GiftVoucher::find(id).await?.or_abort(404)?;
    let is_unpaid = voucher.status == GiftVoucherStatus::Unpaid;
    let online = if is_unpaid {
        my_payments::online(url::signed_route(
            my_gift_voucher_payments::store,
            (company.as_str(), id),
        )?)
        .await?
    } else {
        None
    };
    let ways = if is_unpaid { payments::ways().await? } else { Vec::new() };

    Ok(inertia::render(
        "public/MyGiftVoucher",
        props! {
            "action" => request.full_url(),
            "site_url" => tenancy::company_url(&company),
            "status" => voucher.status,
            "reference" => &voucher.reference,
            "amount_centavos" => voucher.amount_centavos,
            "left_centavos" => voucher.left_centavos(),
            "for_name" => &voucher.for_name,
            "message" => &voucher.message,
            "buyer_name" => &voucher.buyer_name,
            "code" => (voucher.status == GiftVoucherStatus::Active).then(|| voucher.written_code()),
            "refusal_reason" => &voucher.refusal_reason,
            "online" => online,
            "ways" => ways.iter().map(payment_ways::shown).collect::<Vec<Value>>(),
            "today" => philippine_time::today()?,
        },
    ))
}

/// The buyer sent the money and shows the receipt.
pub async fn store(
    Params((_, id)): Params<(String, u64)>,
    input: ValidRequest<MyGiftVoucherForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    for (key, limit) in [
        (format!("voucher-payments:{id}"), Limit::per(10, 1.hour())),
        (
            format!("voucher-payments:{}", connection::of(&request)),
            Limit::per(20, 1.hour()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(status => "There were too many tries. Wait a while, then try again.");
        }
    }

    let proof = payment_ways::photo("proof", form.proof.as_ref()).await?;
    gift_vouchers::show_receipt(id, form.way, form.paid_on, form.reference, proof).await?;
    inertia::flash("toast", "Thank you! We check it and email you the voucher.")?;

    Ok(Redirect::to(request.full_url()))
}
