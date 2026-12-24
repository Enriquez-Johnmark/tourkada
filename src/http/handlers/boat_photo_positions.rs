use laravel::prelude::*;

use crate::actions::boat_photos;
use crate::models::{BoatPhoto, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewPosition {
    /// Counted from zero.
    #[validate(required, max_value(100))]
    position: u32,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    photo: BoatPhoto,
    Valid(form): Valid<NewPosition>,
) -> laravel::Result<Redirect> {
    boat_photos::move_to(&actor, &photo, usize::try_from(form.position)?).await?;

    Ok(Redirect::back())
}
