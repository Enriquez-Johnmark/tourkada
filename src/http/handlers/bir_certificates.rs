use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::tax_details;
use crate::models::{AuditAction, Cover, PortalPolicy, User};
use crate::{pictures, tenancy};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct CertificateForm {
    #[validate(required, mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    photo: UploadedFile,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<CertificateForm>,
) -> laravel::Result<Redirect> {
    let Some(photo) = pictures::store_photo(&form.photo).await? else {
        invalid!(photo => pictures::UNREADABLE);
    };
    let photo = Cover {
        name: photo.name,
        width: photo.width,
        height: photo.height,
        description: "BIR Certificate of Registration".to_owned(),
    };
    replace(&actor, Some(photo)).await?;
    inertia::flash("toast", "Certificate saved. Your site shows it now.")?;

    Ok(redirect!(tax_details::edit))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    replace(&actor, None).await?;
    inertia::flash("toast", "Certificate removed.")?;

    Ok(redirect!(tax_details::edit))
}

async fn replace(actor: &User, photo: Option<Cover>) -> laravel::Result<()> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company {
            bir_certificate: photo.clone()
        })
        .await?;
        pictures::delete(before.bir_certificate.iter().flat_map(|photo| photo.files()).collect()).await?;

        audit::updated(actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await
}
