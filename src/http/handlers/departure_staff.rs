use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct StaffForm {
    #[validate(max_items(50), distinct)]
    user_ids: Vec<u64>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<StaffForm>,
) -> laravel::Result<Redirect> {
    actions::departures::assign(&actor, departure.id, &form.user_ids).await?;
    inertia::flash("toast", "Staff saved.")?;

    Ok(Redirect::back())
}
