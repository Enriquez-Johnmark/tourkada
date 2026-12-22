use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::package_photos;
use crate::models::{PackagePhoto, PortalPolicy, TourPackage, User};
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
    package: TourPackage,
    Valid(form): Valid<NewPhoto>,
) -> laravel::Result<Redirect> {
    let Some(photo) = pictures::store_photo(&form.photo).await? else {
        invalid!(photo => pictures::UNREADABLE);
    };
    package_photos::add(&actor, package.id, photo, &form.description).await?;
    inertia::flash("toast", "Photo added.")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    photo: PackagePhoto,
    Valid(form): Valid<PhotoDescription>,
) -> laravel::Result<Redirect> {
    package_photos::describe(&actor, &photo, &form.description).await?;
    inertia::flash("toast", "Description saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, photo: PackagePhoto) -> laravel::Result<Redirect> {
    package_photos::remove(&actor, &photo).await?;
    inertia::flash("toast", "Photo removed.")?;

    Ok(Redirect::back())
}
