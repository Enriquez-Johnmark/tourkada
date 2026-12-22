use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::affiliate_codes::discount;
use crate::models::{Booking, DiscountKind, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::book_as_agent))]
pub struct DiscountRequestForm {
    #[validate(required)]
    discount_kind: DiscountKind,
    #[validate(
        required_if(discount_kind, "percent"),
        prohibited_unless(discount_kind, "percent"),
        between(1, 100),
        label = "percentage"
    )]
    discount_percent: Option<i64>,
    #[validate(
        required_if(discount_kind, "fixed"),
        prohibited_unless(discount_kind, "fixed"),
        between(1, 100_000_000),
        label = "amount"
    )]
    discount_centavos: Option<i64>,
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(agent): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<DiscountRequestForm>,
) -> laravel::Result<Redirect> {
    let discount = discount(form.discount_kind, form.discount_percent, form.discount_centavos).or_abort(422)?;
    actions::discounts::request(&agent, booking.id, discount, &form.reason).await?;
    inertia::flash(
        "toast",
        "The company has your request. The price stays the same until they approve it.",
    )?;

    Ok(Redirect::back())
}
