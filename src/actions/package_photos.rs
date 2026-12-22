use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{audit, packages};
use crate::models::{AuditAction, PackagePhoto, User};
use crate::pictures::{self, Photo};

const MAX_PHOTOS: usize = 20;

pub async fn all(package_id: u64) -> laravel::Result<Vec<PackagePhoto>> {
    PackagePhoto::query()
        .filter(PackagePhoto::tour_package_id.eq(package_id))
        .order_by(PackagePhoto::position.asc())
        .order_by(PackagePhoto::id.asc())
        .get()
        .await
}

pub async fn add(actor: &User, package_id: u64, photo: Photo, description: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let package = packages::lock(package_id).await?;
        let count = all(package.id).await?.len();

        if count >= MAX_PHOTOS {
            invalid!(photo => format!("A package can have {MAX_PHOTOS} photos. Remove one first."));
        }

        create!(PackagePhoto {
            tour_package_id: package.id,
            name: &photo.name,
            width: photo.width,
            height: photo.height,
            description: description,
            position: i32::try_from(count)?,
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::PackagePhotoAdded,
            &package,
            None,
            json!({ "photo": description }),
        )
        .await
    })
    .await
}

/// Give another package the same photos, in files of its own, so deleting one never empties the other.
pub async fn copy(from: u64, to: u64) -> laravel::Result<()> {
    for photo in all(from).await? {
        let Some(name) = pictures::copy(&photo.name, photo.width).await? else {
            continue;
        };
        create!(PackagePhoto {
            tour_package_id: to,
            name: name,
            ..photo.replicate()
        })
        .await?;
    }

    Ok(())
}

pub async fn describe(actor: &User, photo: &PackagePhoto, description: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let package = packages::lock(photo.tour_package_id).await?;
        let mut photo = PackagePhoto::find_or_fail(photo.id).await?;
        let before = photo.description.clone();

        if before == description {
            return Ok(());
        }

        update!(photo {
            description: description
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::PackagePhotoDescribed,
            &package,
            Some(json!({ "photo": before })),
            json!({ "photo": description }),
        )
        .await
    })
    .await
}

/// Put a photo in another place, and close the gap it leaves.
pub async fn move_to(actor: &User, photo: &PackagePhoto, position: usize) -> laravel::Result<()> {
    db::transaction(async |_| {
        let package = packages::lock(photo.tour_package_id).await?;
        let mut photos = all(package.id).await?;
        let from = photos.iter().position(|other| other.id == photo.id).or_abort(404)?;
        let to = position.min(photos.len() - 1);

        if from == to {
            return Ok(());
        }

        let moved = photos.remove(from);
        photos.insert(to, moved);
        number(photos).await?;
        audit::changed(
            Some(actor),
            AuditAction::PackagePhotoMoved,
            &package,
            Some(json!({ "place": from + 1 })),
            json!({ "place": to + 1 }),
        )
        .await
    })
    .await
}

pub async fn remove(actor: &User, photo: &PackagePhoto) -> laravel::Result<()> {
    db::transaction(async |_| {
        let package = packages::lock(photo.tour_package_id).await?;
        let mut photos = all(package.id).await?;
        let place = photos.iter().position(|other| other.id == photo.id).or_abort(404)?;
        let photo = photos.remove(place);

        photo.clone().delete().await?;
        number(photos).await?;
        pictures::delete(photo.files()).await?;
        audit::changed(
            Some(actor),
            AuditAction::PackagePhotoRemoved,
            &package,
            None,
            json!({ "photo": photo.description }),
        )
        .await
    })
    .await
}

async fn number(photos: Vec<PackagePhoto>) -> laravel::Result<()> {
    for (position, mut photo) in photos.into_iter().enumerate() {
        update!(photo {
            position: i32::try_from(position)?
        })
        .await?;
    }

    Ok(())
}
