use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::actions::{self, audit};
use crate::models::{AuditAction, BlackoutDate, Departure, DepartureSchedule, DepartureStatus, PortalPolicy, User};
use crate::philippine_time;

#[laravel::input(fills = BlackoutDate)]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct BlackoutForm {
    #[validate(required, label = "first day")]
    starts_on: Date,
    #[validate(
        required,
        after_or_equal(starts_on).message("The last day can't be before the first day."),
        label = "last day"
    )]
    ends_on: Date,
    #[validate(required, max_length(150))]
    reason: String,
}

pub async fn index() -> laravel::Result<Page> {
    let today = philippine_time::today()?;
    let blackouts = BlackoutDate::query()
        .filter(BlackoutDate::ends_on.ge(today))
        .order_by(BlackoutDate::starts_on.asc())
        .order_by(BlackoutDate::id.asc())
        .get()
        .await?;
    let departures = match (
        blackouts.iter().map(|blackout| blackout.starts_on).min(),
        blackouts.iter().map(|blackout| blackout.ends_on).max(),
    ) {
        (Some(first), Some(last)) => still_running(first.max(today), last).await?,
        _ => Vec::new(),
    };

    let blackouts: Vec<Value> = blackouts
        .into_iter()
        .map(|blackout| {
            let affected: Vec<&Departure> = departures
                .iter()
                .filter(|departure| blackout.covers(departure.departs_on))
                .collect();

            json!({ "blackout": blackout, "departures": affected })
        })
        .collect();

    Ok(inertia::render(
        "blackout-dates/Index",
        props! { "blackouts" => blackouts, "today" => today },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<BlackoutForm>,
) -> laravel::Result<Redirect> {
    let affected = db::transaction(async |_| {
        let blackout = create!(BlackoutDate { ..&form }).await?;
        audit::created(Some(&actor), AuditAction::BlackoutAdded, &blackout).await?;

        let first = blackout.starts_on.max(philippine_time::today()?);
        still_running(first, blackout.ends_on).await
    })
    .await?;

    let message = match affected.len() {
        0 => "Blackout dates added.".to_owned(),
        1 => "Blackout dates added. One departure is still on them. Cancel it if it won't run.".to_owned(),
        count => format!("Blackout dates added. {count} departures are still on them. Cancel those that won't run."),
    };
    inertia::flash("toast", message)?;

    Ok(redirect!(index))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    blackout_date: BlackoutDate,
) -> laravel::Result<Redirect> {
    let added = db::transaction(async |_| {
        audit::deleted(&actor, AuditAction::BlackoutRemoved, &blackout_date).await?;
        blackout_date.clone().delete().await?;

        let schedules = DepartureSchedule::query()
            .filter(
                DepartureSchedule::starts_on.le(blackout_date.ends_on)
                    & DepartureSchedule::ends_on.ge(blackout_date.starts_on),
            )
            .order_by(DepartureSchedule::id.asc())
            .lock_for_update()
            .get()
            .await?;
        let mut added = 0;

        for schedule in &schedules {
            let before = actions::schedules::Snapshot::of(schedule).await?;
            added += actions::schedules::fill(schedule).await?;
            let after = actions::schedules::Snapshot::of(schedule).await?;
            audit::updated(&actor, AuditAction::ScheduleUpdated, &before, &after).await?;
        }

        Ok(added)
    })
    .await?;

    let message = match added {
        0 => "Blackout dates removed.".to_owned(),
        1 => "Blackout dates removed. Your schedules added one departure.".to_owned(),
        count => format!("Blackout dates removed. Your schedules added {count} departures."),
    };
    inertia::flash("toast", message)?;

    Ok(redirect!(index))
}

async fn still_running(first: Date, last: Date) -> laravel::Result<Vec<Departure>> {
    Departure::query()
        .with(Departure::tour_package)
        .filter(
            Departure::departs_on.between(first, last)
                & Departure::status.is_in([
                    DepartureStatus::Draft,
                    DepartureStatus::Scheduled,
                    DepartureStatus::Confirmed,
                ]),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::id.asc())
        .get()
        .await
}
