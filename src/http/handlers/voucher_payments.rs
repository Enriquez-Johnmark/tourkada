use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payments;
use crate::mail::pesos;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct VoucherPaymentForm {
    #[validate(required, max_length(40))]
    code: String,
}

/// Pay for a booking with the gift voucher of a guest.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<VoucherPaymentForm>,
) -> laravel::Result<Redirect> {
    let payment = payments::use_voucher(Some(&actor), booking.id, &form.code).await?;
    inertia::flash(
        "toast",
        format!("The gift voucher paid {}.", pesos(payment.amount_centavos)),
    )?;

    Ok(Redirect::back())
}
