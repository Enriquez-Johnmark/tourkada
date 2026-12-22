use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::audit;
use crate::models::{AuditAction, PackageStatus, TourPackage, User};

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

/// Lock a package until the surrounding transaction ends, so its history shows the values that were really replaced.
pub async fn lock(id: u64) -> laravel::Result<TourPackage> {
    TourPackage::query()
        .filter(TourPackage::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn transition(
    actor: &User,
    id: u64,
    action: AuditAction,
    next: impl Fn(&TourPackage) -> Result<PackageStatus, String>,
) -> laravel::Result<TourPackage> {
    db::transaction(async |_| {
        let before = lock(id).await?;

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
