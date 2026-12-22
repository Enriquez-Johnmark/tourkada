use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct CancellationForm {
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<CancellationForm>,
) -> laravel::Result<Redirect> {
    actions::departures::cancel(&actor, departure.id, &form.reason).await?;
    inertia::flash("toast", "The departure is cancelled. Its record is kept.")?;

    Ok(Redirect::back())
}
