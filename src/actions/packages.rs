use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::actions::{atomically, audit, package_photos};
use crate::models::{AuditAction, PackageStatus, TourPackage, User};

/// The longest title and web address of a package.
const MAX_NAME: usize = 150;

pub async fn publish(actor: &User, id: u64) -> laravel::Result<TourPackage> {
    transition(actor, id, AuditAction::PackagePublished, |package| {
        if package.status == PackageStatus::Archived {
            return Err("Restore this package before publishing it.".into());
        }

        let missing = package.missing_for_publication();

        if missing.is_empty() {
            Ok(PackageStatus::Published)
        } else {
            Err(format!("Before publishing, add {}.", missing.join(", ")))
        }
    })
    .await
}

pub async fn unpublish(actor: &User, id: u64) -> laravel::Result<TourPackage> {
    transition(actor, id, AuditAction::PackageUnpublished, |package| {
        match package.status {
            PackageStatus::Published => Ok(PackageStatus::Draft),
            _ => Err("This package isn't published.".into()),
        }
    })
    .await
}

pub async fn archive(actor: &User, id: u64) -> laravel::Result<TourPackage> {
    transition(actor, id, AuditAction::PackageArchived, |_| Ok(PackageStatus::Archived)).await
}

pub async fn restore(actor: &User, id: u64) -> laravel::Result<TourPackage> {
    transition(actor, id, AuditAction::PackageRestored, |package| {
        match package.status {
            PackageStatus::Archived => Ok(PackageStatus::Draft),
            _ => Err("This package isn't archived.".into()),
        }
    })
    .await
}

/// Start a new package from this one, as a draft with its own photos.
pub async fn copy(actor: &User, id: u64) -> laravel::Result<TourPackage> {
    atomically(async || {
        let package = lock_trip(id).await?;
        let title: String = format!("Copy of {}", package.title).chars().take(MAX_NAME).collect();
        let copy = create!(TourPackage {
            title: title,
            slug: free_slug(&package.slug).await?,
            status: PackageStatus::Draft,
            published_at: None::<Timestamp>,
            // Two pages with the same title compete in search results...
            seo_title: None::<String>,
            ..package.replicate()
        })
        .await?;
        audit::created(Some(actor), AuditAction::PackageCreated, &copy).await?;
        package_photos::copy(package.id, copy.id).await?;

        Ok(copy)
    })
    .await
}

async fn free_slug(slug: &str) -> laravel::Result<String> {
    for number in 1.. {
        let ending = match number {
            1 => "-copy".to_owned(),
            _ => format!("-copy-{number}"),
        };
        let start: String = slug.chars().take(MAX_NAME - ending.len()).collect();
        let slug = format!("{}{ending}", start.trim_end_matches('-'));

        if !TourPackage::query()
            .filter(TourPackage::slug.eq(&slug))
            .exists()
            .await?
        {
            return Ok(slug);
        }
    }

    unreachable!("there is always another number")
}

/// Lock a package until the surrounding transaction ends, so its history shows the values that were really replaced.
pub async fn lock(id: u64) -> laravel::Result<TourPackage> {
    TourPackage::query()
        .filter(TourPackage::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

/// The same for a package that is a trip. A ride has pages of its own.
pub async fn lock_trip(id: u64) -> laravel::Result<TourPackage> {
    let package = lock(id).await?;
    laravel::abort_if(package.is_ride, 404)?;

    Ok(package)
}

async fn transition(
    actor: &User,
    id: u64,
    action: AuditAction,
    next: impl Fn(&TourPackage) -> Result<PackageStatus, String>,
) -> laravel::Result<TourPackage> {
    atomically(async || {
        let before = lock_trip(id).await?;

        let status = match next(&before) {
            Ok(status) => status,
            Err(message) => invalid!(status => message),
        };

        let published_at = match status {
            PackageStatus::Published => before.published_at.or_else(|| Some(laravel::now().timestamp())),
            _ => None,
        };

        let mut package = before.clone();
        update!(package {
            status: status,
            published_at: published_at
        })
        .await?;
        audit::updated(actor, action, &before, &package).await?;

        Ok(package)
    })
    .await
}
