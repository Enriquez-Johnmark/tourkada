use laravel::inertia;
use laravel::prelude::*;

use crate::actions::rides;
use crate::models::{Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct VanForm {
    #[validate(required, label = "van")]
    vehicle_id: u64,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<VanForm>,
) -> laravel::Result<Redirect> {
    rides::switch_van(&actor, departure.id, form.vehicle_id).await?;
    inertia::flash("toast", "The ride has its new van.")?;

    Ok(Redirect::back())
}
