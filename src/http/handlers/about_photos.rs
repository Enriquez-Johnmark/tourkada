use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{self, audit};
use crate::http::handlers::site_pages;
use crate::models::{AuditAction, Cover, PortalPolicy, User};
use crate::{pictures, tenancy};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct AboutPhotoForm {
    #[validate(required, mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    photo: UploadedFile,
    #[validate(required, max_length(200))]
    description: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<AboutPhotoForm>,
) -> laravel::Result<Redirect> {
    let Some(photo) = pictures::store_photo(&form.photo).await? else {
        invalid!(photo => pictures::UNREADABLE);
    };
    let photo = Cover {
        name: photo.name,
        width: photo.width,
        height: photo.height,
        description: form.description,
    };
    replace(&actor, Some(photo)).await?;
    inertia::flash("toast", "Photo saved.")?;

    Ok(redirect!(site_pages::edit))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    replace(&actor, None).await?;
    inertia::flash("toast", "Photo removed.")?;

    Ok(redirect!(site_pages::edit))
}

async fn replace(actor: &User, photo: Option<Cover>) -> laravel::Result<()> {
    db::transaction(async |_| {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company {
            about_photo: photo.clone()
        })
        .await?;
        pictures::delete(before.about_photo.iter().flat_map(|photo| photo.files()).collect()).await?;

        audit::updated(actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await
}
