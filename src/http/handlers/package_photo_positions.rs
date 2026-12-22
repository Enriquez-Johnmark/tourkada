use laravel::prelude::*;

use crate::actions::package_photos;
use crate::models::{PackagePhoto, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewPosition {
    /// Counted from zero.
    #[validate(required, max_value(100))]
    position: u32,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    photo: PackagePhoto,
    Valid(form): Valid<NewPosition>,
) -> laravel::Result<Redirect> {
    package_photos::move_to(&actor, &photo, usize::try_from(form.position)?).await?;

    Ok(Redirect::back())
}
