use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::public::tours;
use crate::models::{AuditAction, Cover, PortalPolicy, User};
use crate::{philippine_time, pictures, tenancy};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct FirstPageForm {
    #[validate(max_length(70))]
    headline: Option<String>,
    #[validate(max_length(200), label = "line under the headline")]
    headline_text: Option<String>,
    /// A new photo. Without one, the saved photo stays unless `removes_photo` is set.
    #[validate(mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    photo: Option<UploadedFile>,
    #[validate(max_length(200))]
    description: Option<String>,
    #[serde(default)]
    removes_photo: bool,
}

/// The top of the booking site's first page, with everything needed to show it before it is saved.
pub async fn edit() -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "settings/FirstPage",
        props! {
            "first_page" => company.first_page(),
            "tours" => tours::bookable().await?,
            "today" => philippine_time::today()?,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<FirstPageForm>,
) -> laravel::Result<Redirect> {
    let has_photo = match &form.photo {
        Some(_) => true,
        None => !form.removes_photo && tenancy::company().await?.headline_photo.is_some(),
    };

    if has_photo && form.description.is_none() {
        invalid!(description => "Say what the photo shows.");
    }

    let new = match &form.photo {
        Some(file) => match pictures::store_photo(file).await? {
            Some(photo) => Some(photo),
            None => invalid!(photo => pictures::UNREADABLE),
        },
        None => None,
    };

    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let old = before.headline_photo.as_deref().cloned();
        let photo = match &new {
            Some(photo) => Some(Cover {
                name: photo.name.clone(),
                width: photo.width,
                height: photo.height,
                description: form.description.clone().unwrap_or_default(),
            }),
            None => old.clone().filter(|_| !form.removes_photo).map(|photo| Cover {
                description: form.description.clone().unwrap_or(photo.description),
                ..photo
            }),
        };

        if let Some(old) = &old
            && photo.as_ref().is_none_or(|photo| photo.name != old.name)
        {
            pictures::delete(old.files()).await?;
        }

        let mut company = before.clone();
        update!(company {
            headline: form.headline.clone(),
            headline_text: form.headline_text.clone(),
            headline_photo: photo,
        })
        .await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "First page saved.")?;

    Ok(redirect!(edit))
}
