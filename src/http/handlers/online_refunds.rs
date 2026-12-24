use laravel::inertia;
use laravel::prelude::*;

use crate::actions::online_refunds;
use crate::models::{Booking, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct OnlineRefundForm {
    #[validate(required, min_value(100), max_value(10_000_000_000), label = "amount")]
    amount_centavos: i64,
}

/// Give money back through the provider that took it.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<OnlineRefundForm>,
) -> laravel::Result<Redirect> {
    online_refunds::ask(&actor, booking.id, form.amount_centavos).await?;
    inertia::flash("toast", "On its way. The guest hears about it once the money has left.")?;

    Ok(Redirect::back())
}
