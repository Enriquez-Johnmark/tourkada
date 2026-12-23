use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct VehiclesForm {
    #[validate(max_items(50), distinct)]
    vehicle_ids: Vec<u64>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<VehiclesForm>,
) -> laravel::Result<Redirect> {
    actions::vehicles::assign(&actor, departure.id, &form.vehicle_ids).await?;
    inertia::flash("toast", "Vans and boats saved.")?;

    Ok(Redirect::back())
}
