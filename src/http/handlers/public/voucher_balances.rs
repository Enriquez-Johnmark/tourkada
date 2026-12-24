use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions;
use crate::http::handlers::public::gift_vouchers;
use crate::mail::pesos;

#[laravel::input]
#[validate(anyone)]
pub struct VoucherBalanceForm {
    #[validate(required, max_length(40))]
    code: String,
}

/// Say what is left on a voucher, to whoever has its code.
pub async fn store(input: ValidRequest<VoucherBalanceForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    gift_vouchers::refuse_guessing(&request).await?;
    let Some(voucher) = actions::gift_vouchers::with_code(&form.code).await? else {
        invalid!(code => "We don't know this code. Check each letter and number.");
    };
    inertia::flash(
        "toast",
        match voucher.left_centavos() {
            0 => "Everything on this voucher is used.".to_owned(),
            left => format!("{} is left on this voucher. It never expires.", pesos(left)),
        },
    )?;

    Ok(Redirect::back())
}
