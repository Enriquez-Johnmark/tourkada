use laravel::db;
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::audit;
use crate::mail::{StaffAlert, long_day};
use crate::models::{AuditAction, Departure, ReportPhoto, Role, TripReport, TripReportKind, User};
use crate::pictures;

/// The newest first.
pub async fn of(departure: &Departure) -> laravel::Result<Vec<TripReport>> {
    TripReport::query()
        .filter(TripReport::departure_id.eq(departure.id))
        .order_by(TripReport::id.desc())
        .get()
        .await
}

/// Write down what happened. An incident emails the office at once.
pub async fn add(
    actor: &User,
    departure_id: u64,
    kind: TripReportKind,
    body: String,
    photo: Option<ReportPhoto>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let departure = Departure::query()
            .with(Departure::tour_package)
            .find_or_fail(departure_id)
            .await?;

        if !departure.has_started()? {
            invalid!(status => "You can write this from the day of the trip.");
        }

        create!(TripReport {
            departure_id: departure.id,
            kind: kind,
            body: body,
            photo: photo.map(laravel::db::Json),
            author_name: actor.name.as_str(),
        })
        .await?;
        // Its words may be about someone's health, so the history leaves them out...
        audit::changed(
            Some(actor),
            AuditAction::TripReported,
            &departure,
            None,
            json!({ "kind": kind }),
        )
        .await?;

        if kind == TripReportKind::Incident {
            tell_office(actor, &departure).await?;
        }

        Ok(())
    })
    .await
}

/// The trips with an incident that nobody dealt with, the oldest first.
pub async fn open_incidents() -> laravel::Result<Vec<Value>> {
    Ok(Departure::query()
        .with(Departure::tour_package)
        .has_where(
            Departure::trip_reports,
            TripReport::kind.eq(TripReportKind::Incident) & TripReport::resolved_at.is_null(),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?
        .iter()
        .map(|departure| {
            json!({ "id": departure.id, "title": departure.tour_package.title, "departs_on": departure.departs_on })
        })
        .collect())
}

/// A Manager is done with it.
pub async fn resolve(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut report = lock(id).await?;

        if report.resolved_at.is_some() {
            return Ok(());
        }

        update!(report {
            resolved_at: laravel::now(),
            resolved_by: actor.name.as_str(),
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::TripReportResolved,
            &*report.departure,
            None,
            json!({ "kind": report.kind }),
        )
        .await
    })
    .await
}

pub async fn delete(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let report = lock(id).await?;
        audit::changed(
            Some(actor),
            AuditAction::TripReportDeleted,
            &*report.departure,
            Some(json!({ "kind": report.kind })),
            json!({}),
        )
        .await?;

        erase(report).await
    })
    .await
}

/// Delete what was written about trips before this day, because it can be about guests.
pub async fn delete_before(day: Date) -> laravel::Result<()> {
    for report in TripReport::query()
        .filter(TripReport::departure.exists_where(Departure::departs_on.lt(day)))
        .get()
        .await?
    {
        erase(report).await?;
    }

    Ok(())
}

async fn erase(report: TripReport) -> laravel::Result<()> {
    let files = report.photo.as_ref().map(|photo| photo.files()).unwrap_or_default();
    report.delete().await?;

    pictures::delete(files).await
}

async fn lock(id: u64) -> laravel::Result<TripReport> {
    TripReport::query()
        .with(TripReport::departure.with(Departure::tour_package))
        .filter(TripReport::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

/// It repeats nothing of the report, because email can be forwarded.
async fn tell_office(actor: &User, departure: &Departure) -> laravel::Result<()> {
    let managers = User::query()
        .filter(User::suspended_at.is_null() & User::role.is_in([Role::Admin, Role::Manager]))
        .order_by(User::id.asc())
        .get()
        .await?;
    let item = (
        format!("{}, {}", departure.tour_package.title, long_day(departure.departs_on)),
        format!("/departures/{}/reports", departure.id),
    );

    for manager in managers {
        let alert = StaffAlert::about(
            "An incident on a trip",
            &format!(
                "{} reported an incident. Read it now and call them if they need help.",
                actor.name
            ),
            std::slice::from_ref(&item),
        )
        .await?;
        mail::to(&manager).queue(alert).await?;
    }

    Ok(())
}
