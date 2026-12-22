use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::{audit, packages};
use crate::models::{AuditAction, BlackoutDate, Departure, DepartureStatus, PackageStatus, User};

pub async fn schedule(actor: &User, id: u64) -> laravel::Result<Departure> {
    transition(
        actor,
        id,
        AuditAction::DepartureScheduled,
        DepartureStatus::Scheduled,
        None,
    )
    .await
}

pub async fn confirm(actor: &User, id: u64) -> laravel::Result<Departure> {
    transition(
        actor,
        id,
        AuditAction::DepartureConfirmed,
        DepartureStatus::Confirmed,
        None,
    )
    .await
}

pub async fn complete(actor: &User, id: u64) -> laravel::Result<Departure> {
    transition(
        actor,
        id,
        AuditAction::DepartureCompleted,
        DepartureStatus::Completed,
        None,
    )
    .await
}

pub async fn cancel(actor: &User, id: u64, reason: &str) -> laravel::Result<Departure> {
    transition(
        actor,
        id,
        AuditAction::DepartureCancelled,
        DepartureStatus::Cancelled,
        Some(reason),
    )
    .await
}

/// Remove a draft, which nobody outside the company has seen. Every other departure is kept.
pub async fn delete_draft(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let departure = lock(id).await?;

        if departure.status != DepartureStatus::Draft {
            invalid!(status => "Only a draft can be deleted. Cancel this departure instead.");
        }

        audit::deleted(actor, AuditAction::DepartureDeleted, &departure).await?;
        departure.delete().await?;

        Ok(())
    })
    .await
}

/// Lock a departure and load its package, until the surrounding transaction ends.
pub async fn lock(id: u64) -> laravel::Result<Departure> {
    Departure::query()
        .with(Departure::tour_package)
        .filter(Departure::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

/// Why nothing may run on this day, when it is one of the company's blackout dates.
pub async fn blackout_message(day: Date) -> laravel::Result<Option<String>> {
    let blackout = BlackoutDate::covering(day).await?;

    Ok(blackout.map(|blackout| format!("Nothing runs on this date: {}. Choose another one.", blackout.reason)))
}

async fn transition(
    actor: &User,
    id: u64,
    action: AuditAction,
    next: DepartureStatus,
    reason: Option<&str>,
) -> laravel::Result<Departure> {
    db::transaction(async |_| {
        let before = lock(id).await?;

        if !before.status.can_become(next) {
            invalid!(status => format!(
                "This departure is {}, so it can't become {}.",
                before.status.word(),
                next.word()
            ));
        }

        if next == DepartureStatus::Scheduled {
            // Locked too, so the package can't be unpublished at the same moment...
            let package = packages::lock(before.tour_package_id).await?;

            if package.status != PackageStatus::Published {
                invalid!(status => format!("Publish {} before you schedule its departures.", package.title));
            }

            if before.has_left()? {
                invalid!(status => "This date has passed. Choose a later one before you schedule it.");
            }

            if let Some(message) = blackout_message(before.departs_on).await? {
                invalid!(status => message);
            }
        }

        if next == DepartureStatus::Completed && !before.has_left()? {
            invalid!(status => "This trip hasn't left yet. You can complete it after its departure time.");
        }

        let mut departure = before.clone();
        update!(departure {
            status: next,
            cancellation_reason: reason
        })
        .await?;
        audit::updated(actor, action, &before, &departure).await?;

        Ok(departure)
    })
    .await
}
