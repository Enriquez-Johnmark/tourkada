use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::boats;
use crate::http::handlers::{departure_bookings, vehicle_offers};
use crate::models::{Departure, PortalPolicy, User, Vehicle};

/// A trip for one group, for someone who calls.
#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct BoatTripForm {
    #[validate(required, label = "trip")]
    tour_package_id: u64,
    #[validate(required)]
    day: Date,
}

/// Another day for a group that has a boat to itself.
#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewDayForm {
    #[validate(required)]
    day: Date,
    /// The group wanted it, so a later day doesn't make it cheaper for them to cancel.
    #[serde(default)]
    asked_by_group: bool,
}

/// The boat is only taken once the booking on the next page is saved.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    vehicle: Vehicle,
    Valid(form): Valid<BoatTripForm>,
) -> laravel::Result<Redirect> {
    vehicle_offers::refuse_other_kinds(&vehicle).await?;
    let departure = boats::plan(Some(&actor), vehicle.id, form.tour_package_id, form.day).await?;

    Ok(redirect!(departure_bookings::create, &departure))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<NewDayForm>,
) -> laravel::Result<Redirect> {
    boats::move_day(&actor, departure.id, form.day, form.asked_by_group).await?;
    inertia::flash("toast", "The trip is on its new day.")?;

    Ok(Redirect::back())
}
