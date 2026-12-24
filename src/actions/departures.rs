use std::borrow::Cow;

use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::audit::{self, Auditable};
use crate::actions::packages;
use crate::actions::points;
use crate::actions::{atomically, date_changes};
use crate::models::{AuditAction, AuditArea, BlackoutDate, Departure, DepartureStatus, PackageStatus, Role, User};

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

/// Cancel several trips of one day, such as when the port is closed: all of them, or none.
pub async fn cancel_day(actor: &User, day: Date, ids: &[u64], reason: &str) -> laravel::Result<usize> {
    atomically(async || {
        // From the lowest ID up, as everywhere, so two people who do this never wait for each other...
        let departures = date_changes::lock(&ids.iter().copied().map(Some).collect::<Vec<_>>()).await?;

        if departures.len() != ids.len() || departures.iter().any(|departure| departure.departs_on != day) {
            invalid!(departure_ids => "These trips changed. Open this page again.");
        }

        for departure in &departures {
            cancel(actor, departure.id, reason).await?;
        }

        Ok(departures.len())
    })
    .await
}

/// Remove a draft, which nobody outside the company has seen. Every other departure is kept.
pub async fn delete_draft(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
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

/// Who runs a departure, as the audit log keeps it.
#[derive(Serialize)]
struct Crew {
    departure: Departure,
    staff: Vec<String>,
}

impl Auditable for Crew {
    const AREA: AuditArea = AuditArea::Departure;

    fn audit_id(&self) -> u64 {
        self.departure.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.departure.audit_label()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        Ok(json!({ "staff": self.staff }))
    }
}

/// Choose who runs a departure. Two trips at once for one person are allowed, because the page warns about them.
pub async fn assign(actor: &User, id: u64, user_ids: &[u64]) -> laravel::Result<()> {
    atomically(async || {
        let departure = lock(id).await?;

        if departure.status.is_final() {
            invalid!(user_ids => format!("This departure is {}, so its staff can't change.", departure.status.word()));
        }

        // Counting only this company's active staff refuses suspended people, agents and anyone else's IDs...
        let chosen = User::query()
            .filter(
                User::id.is_in(user_ids.iter().copied())
                    & User::suspended_at.is_null()
                    & User::role.is_in([Role::Admin, Role::Manager, Role::FieldStaff]),
            )
            .count()
            .await?;

        if chosen != u64::try_from(user_ids.len())? {
            invalid!(user_ids => "Someone you chose was suspended or removed. Check the list and save again.");
        }

        let before = crew(&departure).await?;
        departure.staff().sync(user_ids).await?;
        let after = crew(&departure).await?;

        audit::updated(actor, AuditAction::DepartureStaffChanged, &before, &after).await
    })
    .await
}

async fn crew(departure: &Departure) -> laravel::Result<Crew> {
    let staff = departure
        .staff()
        .query()
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .get()
        .await?;

    Ok(Crew {
        departure: departure.clone(),
        staff: staff.into_iter().map(|user| user.name).collect(),
    })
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
    atomically(async || {
        let before = lock(id).await?;

        if !before.status.can_become(next) {
            invalid!(status => format!(
                "This departure is {}, so it can't become {}.",
                before.status.word(),
                next.word()
            ));
        }

        if before.is_moving && next != DepartureStatus::Cancelled {
            invalid!(status => "The guests of this departure were asked to move. Withdraw that first, or wait for \
                their answers.");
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
            is_moving: false,
            cancellation_reason: reason,
        })
        .await?;
        audit::updated(actor, action, &before, &departure).await?;

        if let Some(reason) = reason {
            date_changes::ask_after_cancellation(actor, &departure, reason).await?;
        }

        if next == DepartureStatus::Completed {
            points::give(actor, &departure).await?;
        }

        Ok(departure)
    })
    .await
}
