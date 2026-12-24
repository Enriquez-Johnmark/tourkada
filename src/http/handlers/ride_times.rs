use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::rides;
use crate::models::{Departure, PortalPolicy, User};

/// Another day or time for a ride.
#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewTimeForm {
    #[validate(required)]
    day: Date,
    #[validate(required, date_format("%H:%M"))]
    time: String,
    /// The guest wanted it, so a later day doesn't make it cheaper for them to cancel.
    #[serde(default)]
    asked_by_guest: bool,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<NewTimeForm>,
) -> laravel::Result<Redirect> {
    rides::move_to(&actor, departure.id, form.day, &form.time, form.asked_by_guest).await?;
    inertia::flash("toast", "The ride has its new time.")?;

    Ok(Redirect::back())
}
