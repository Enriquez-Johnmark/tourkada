use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{DiscountRequest, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct RefusalForm {
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    discount_request: DiscountRequest,
    Valid(form): Valid<RefusalForm>,
) -> laravel::Result<Redirect> {
    actions::discounts::refuse(&actor, discount_request.id, &form.reason).await?;
    inertia::flash("toast", "Discount refused. The price stays the same.")?;

    Ok(Redirect::back())
}
