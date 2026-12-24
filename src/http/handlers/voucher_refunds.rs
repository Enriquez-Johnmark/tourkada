use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payments;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct VoucherRefundForm {
    #[validate(required, min_value(1), max_value(10_000_000_000), label = "amount")]
    amount_centavos: i64,
}

/// Put back on a gift voucher what it paid for a booking.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<VoucherRefundForm>,
) -> laravel::Result<Redirect> {
    payments::put_back_on_vouchers(&actor, booking.id, form.amount_centavos).await?;
    inertia::flash("toast", "It is back on the voucher, and the guest hears about it.")?;

    Ok(Redirect::back())
}
