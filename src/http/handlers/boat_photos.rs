use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::boat_photos;
use crate::models::{BoatPhoto, PortalPolicy, User, Vehicle};
use crate::pictures;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewPhoto {
    #[validate(required, mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    photo: UploadedFile,
    #[validate(required, max_length(200))]
    description: String,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct PhotoDescription {
    #[validate(required, max_length(200))]
    description: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    boat: Vehicle,
    Valid(form): Valid<NewPhoto>,
) -> laravel::Result<Redirect> {
    let Some(photo) = pictures::store_photo(&form.photo).await? else {
        invalid!(photo => pictures::UNREADABLE);
    };
    boat_photos::add(&actor, boat.id, photo, &form.description).await?;
    inertia::flash("toast", "Photo added.")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    photo: BoatPhoto,
    Valid(form): Valid<PhotoDescription>,
) -> laravel::Result<Redirect> {
    boat_photos::describe(&actor, &photo, &form.description).await?;
    inertia::flash("toast", "Description saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, photo: BoatPhoto) -> laravel::Result<Redirect> {
    boat_photos::remove(&actor, &photo).await?;
    inertia::flash("toast", "Photo removed.")?;

    Ok(Redirect::back())
}
