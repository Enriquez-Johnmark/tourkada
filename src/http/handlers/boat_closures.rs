use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::boats;
use crate::http::handlers::vehicle_offers;
use crate::models::{BoatClosure, PortalPolicy, User, Vehicle};

/// Days when nobody can book a boat or a van.
#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ClosureForm {
    #[validate(required, label = "first day")]
    starts_on: Date,
    #[validate(
        required,
        after_or_equal(starts_on).message("The last day can't be before the first day."),
        label = "last day"
    )]
    ends_on: Date,
    #[validate(max_length(200))]
    reason: Option<String>,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    vehicle: Vehicle,
    Valid(form): Valid<ClosureForm>,
) -> laravel::Result<Redirect> {
    vehicle_offers::refuse_unrented(&vehicle).await?;
    boats::close(&actor, vehicle.id, form.starts_on, form.ends_on, form.reason.as_deref()).await?;
    inertia::flash("toast", "These days are closed.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, closure: BoatClosure) -> laravel::Result<Redirect> {
    boats::reopen(&actor, &closure).await?;
    inertia::flash("toast", "These days are open again.")?;

    Ok(Redirect::back())
}
