use laravel::prelude::*;
use laravel::time::SignedDuration;

use crate::actions::payments;
use crate::models::{Booking, CheckInPolicy, User};

#[laravel::input]
#[validate(authorize(CheckInPolicy::collect, route))]
pub struct CashForm {
    #[validate(required, min_value(1), max_value(10_000_000_000), label = "amount")]
    amount_centavos: i64,
    /// Made up by the phone, so the same money sent twice counts once.
    #[validate(required, min_length(16), max_length(64))]
    key: String,
    /// How many milliseconds ago the guide got it, when the phone had no signal.
    #[serde(default)]
    #[validate(between(0, 2_592_000_000))]
    ago: i64,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<CashForm>,
) -> laravel::Result<Redirect> {
    let ago = SignedDuration::from_millis(form.ago);
    payments::collect(&actor, booking.id, &form.key, form.amount_centavos, ago).await?;

    Ok(Redirect::back())
}
