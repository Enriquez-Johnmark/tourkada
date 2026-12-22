use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{DiscountRequest, User};

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    discount_request: DiscountRequest,
) -> laravel::Result<Redirect> {
    actions::discounts::approve(&actor, discount_request.id).await?;
    inertia::flash("toast", "Discount approved. The larger discount applies to each guest.")?;

    Ok(Redirect::back())
}
