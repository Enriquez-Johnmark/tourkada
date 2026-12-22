use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::models::{Cover, PortalPolicy, Post, User};
use crate::pictures;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct CoverForm {
    #[validate(required, mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    photo: UploadedFile,
    #[validate(required, max_length(200))]
    description: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    post: Post,
    Valid(form): Valid<CoverForm>,
) -> laravel::Result<Redirect> {
    let Some(photo) = pictures::store_photo(&form.photo).await? else {
        invalid!(photo => pictures::UNREADABLE);
    };
    let cover = Cover {
        name: photo.name,
        width: photo.width,
        height: photo.height,
        description: form.description,
    };
    actions::posts::set_cover(&actor, post.id, Some(cover)).await?;
    inertia::flash("toast", "Photo saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    actions::posts::set_cover(&actor, post.id, None).await?;
    inertia::flash("toast", "Photo removed.")?;

    Ok(Redirect::back())
}
