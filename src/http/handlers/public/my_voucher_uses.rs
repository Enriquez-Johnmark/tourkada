use laravel::context;
use laravel::inertia;
use laravel::prelude::*;
use laravel::url;
use laravel::validation::ValidRequest;

use crate::actions::{audit, payments};
use crate::http::handlers::public::{gift_vouchers, my_payments};
use crate::mail::pesos;

#[laravel::input]
#[validate(anyone)]
pub struct MyVoucherUseForm {
    #[validate(required, max_length(40))]
    code: String,
}

/// Pay for a booking with a gift voucher.
pub async fn store(
    Params((company, id)): Params<(String, u64)>,
    input: ValidRequest<MyVoucherUseForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    gift_vouchers::refuse_guessing(&request).await?;
    context::add_hidden(audit::CUSTOMER, true);
    let payment = payments::use_voucher(None, id, &form.code).await?;
    inertia::flash(
        "toast",
        format!("Thank you! Your gift voucher paid {}.", pesos(payment.amount_centavos)),
    )?;

    Ok(Redirect::to(url::signed_route(my_payments::show, (company, id))?))
}
