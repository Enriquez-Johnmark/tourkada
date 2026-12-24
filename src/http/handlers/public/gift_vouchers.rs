use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::gift_vouchers::{self, NewVoucher};
use crate::rules::VoucherAmount;
use crate::{connection, tenancy};

#[laravel::input]
#[validate(anyone)]
pub struct GiftVoucherForm {
    #[validate(required, VoucherAmount, label = "amount")]
    amount_centavos: i64,
    #[validate(max_length(80), label = "name")]
    for_name: Option<String>,
    #[validate(max_length(300))]
    message: Option<String>,
    #[validate(required, max_length(150), label = "name")]
    buyer_name: String,
    #[validate(required, email, max_length(255), label = "email address")]
    buyer_email: String,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

/// Buy a voucher, or see what is left on one. The second stays possible after the company stopped selling them.
pub async fn create() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let is_on_sale = gift_vouchers::are_on_sale(&company).await?;
    laravel::abort_unless(is_on_sale || gift_vouchers::are_in_use().await?, 404)?;
    head::merge(
        Head::new()
            .title("Gift vouchers")
            .description(format!(
                "Give a trip with {}. They choose which one and when, and the voucher never expires.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render(
        "public/GiftVouchers",
        props! { "is_on_sale" => is_on_sale },
    ))
}

/// Order one. The next page says how to pay.
pub async fn store(input: ValidRequest<GiftVoucherForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    laravel::abort_unless(gift_vouchers::are_on_sale(&tenancy::company().await?).await?, 404)?;

    if form.website.is_some() {
        invalid!(status => "We couldn't take this order. Call us and we'll help.");
    }

    let email = form.buyer_email.to_lowercase();

    for (key, limit) in [
        (format!("gift-vouchers:{email}"), Limit::per(5, 1.hour())),
        (
            format!("gift-vouchers:{}", connection::of(&request)),
            Limit::per(10, 1.hour()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(status => "There were too many orders. Wait a while, then try again.");
        }
    }

    let voucher = gift_vouchers::order(NewVoucher {
        amount_centavos: form.amount_centavos,
        for_name: form.for_name,
        message: form.message,
        buyer_name: Some(form.buyer_name),
        buyer_email: Some(form.buyer_email),
    })
    .await?;

    Ok(Redirect::to(gift_vouchers::link(&voucher).await?))
}

/// Nobody finds a code by trying many. Every place where a guest types one counts together.
pub async fn refuse_guessing(request: &Request) -> laravel::Result<()> {
    let key = format!("gift-voucher-codes:{}", connection::of(request));

    if rate_limit::attempt(&key, Limit::per(20, 1.hour())).await?.is_err() {
        invalid!(code => "There were too many tries. Wait a while, then try again.");
    }

    Ok(())
}
