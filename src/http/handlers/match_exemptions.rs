use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payment_matching;
use crate::models::{OnlinePayment, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ExemptionForm {
    #[validate(required, max_length(300))]
    reason: String,
}

/// Leave something that doesn't match as it is.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    online_payment: OnlinePayment,
    Valid(form): Valid<ExemptionForm>,
) -> laravel::Result<Redirect> {
    payment_matching::leave(&actor, online_payment.id, &form.reason).await?;
    inertia::flash("toast", "Off the list. Your reason is in the history.")?;

    Ok(Redirect::back())
}
