use laravel::inertia;
use laravel::prelude::*;

use crate::actions::reviews;
use crate::models::{HiddenBecause, PortalPolicy, Review, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct HidingForm {
    #[validate(required, label = "reason")]
    because: HiddenBecause,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    review: Review,
    Valid(form): Valid<HidingForm>,
) -> laravel::Result<Redirect> {
    reviews::hide(&actor, review.id, form.because).await?;
    inertia::flash("toast", "The review is off the site.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, review: Review) -> laravel::Result<Redirect> {
    reviews::show(&actor, review.id).await?;
    inertia::flash("toast", "The review is on the site again.")?;

    Ok(Redirect::back())
}
