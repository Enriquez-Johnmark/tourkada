use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::bookings;
use crate::models::{Booking, Guest, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ExtrasForm {
    #[serde(default)]
    #[validate(max_items(20), each(max_length(60)))]
    names: Vec<String>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    guest: Guest,
    Valid(form): Valid<ExtrasForm>,
) -> laravel::Result<Redirect> {
    actions::extras::change(&actor, booking.id, guest.id, &form.names).await?;
    inertia::flash("toast", "Extras saved.")?;

    Ok(redirect!(bookings::show, &booking))
}
