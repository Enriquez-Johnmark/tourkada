use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payment_matching;
use crate::models::{OnlinePayment, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct FoundRefundForm {
    #[validate(required, min_value(1), max_value(10_000_000_000), label = "amount")]
    amount_centavos: i64,
}

/// Write down what went back to the guest at the provider.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    online_payment: OnlinePayment,
    Valid(form): Valid<FoundRefundForm>,
) -> laravel::Result<Redirect> {
    payment_matching::write_down(&actor, online_payment.id, form.amount_centavos).await?;
    inertia::flash("toast", "Written down as a refund.")?;

    Ok(Redirect::back())
}
