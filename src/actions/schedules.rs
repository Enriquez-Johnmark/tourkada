use std::borrow::Cow;
use std::collections::BTreeSet;

use laravel::model::{row, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::Value;

use crate::actions::audit::{self, Auditable};
use crate::actions::{atomically, packages};
use crate::models::{
    AuditAction, AuditArea, BlackoutDate, Booking, DateChange, Departure, DepartureSchedule, DepartureStatus,
    PackageStatus, TourPackage, User,
};
use crate::{philippine_time, time_zones};

/// A schedule as the audit log keeps it: with the number of departures it still has to come.
#[derive(Serialize)]
pub struct Snapshot {
    schedule: DepartureSchedule,
    upcoming: i64,
}

impl Snapshot {
    pub async fn of(schedule: &DepartureSchedule) -> laravel::Result<Self> {
        let mut schedule = schedule.clone();
        schedule.load(DepartureSchedule::tour_package).await?;

        let upcoming = Departure::query()
            .filter(
                Departure::departure_schedule_id.eq(schedule.id)
                    & Departure::departs_on.ge(philippine_time::today()?)
                    & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]),
            )
            .count()
            .await?;

        Ok(Self {
            schedule,
            upcoming: upcoming.try_into()?,
        })
    }
}

impl Auditable for Snapshot {
    const AREA: AuditArea = AuditArea::Departure;

    fn audit_id(&self) -> u64 {
        self.schedule.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.schedule.tour_package.title.as_str().into()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        let mut fields = serde_json::to_value(self.schedule.without_relations())?;
        fields["package"] = self.schedule.tour_package.title.clone().into();
        fields["upcoming_departures"] = self.upcoming.into();

        if let Value::Object(fields) = &mut fields {
            fields.remove("tour_package_id");
        }

        Ok(fields)
    }
}

/// Lock a schedule until the surrounding transaction ends, so two people can't fill it at once.
pub async fn lock(id: u64) -> laravel::Result<DepartureSchedule> {
    DepartureSchedule::query()
        .filter(DepartureSchedule::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

/// Make the upcoming departures match the schedule. Those someone decided about stay as they are.
pub async fn apply(schedule: &DepartureSchedule) -> laravel::Result<()> {
    let mut wanted = days_to_run(schedule).await?;

    if wanted.is_empty() {
        invalid!(ends_on => "No departure falls on these days. Check the days, the dates and your blackout dates.");
    }

    let package = packages::lock_trip(schedule.tour_package_id).await?;

    if package.status != PackageStatus::Published {
        invalid!(tour_package_id => format!("Publish {} before you schedule its departures.", package.title));
    }

    for mut departure in replaceable(schedule).await? {
        if wanted.contains(&departure.departs_on) {
            update!(departure {
                departure_time: &schedule.departure_time,
                min_pax: schedule.min_pax,
                capacity: schedule.capacity,
                decision_on: schedule.decision_on(departure.departs_on),
            })
            .await?;
        } else {
            departure.delete().await?;
        }
    }

    add_missing(schedule, &mut wanted).await?;

    Ok(())
}

/// Create only what is missing, and return how many departures that was.
pub async fn fill(schedule: &DepartureSchedule) -> laravel::Result<usize> {
    let package = packages::lock_trip(schedule.tour_package_id).await?;

    if package.status != PackageStatus::Published {
        return Ok(0);
    }

    let mut wanted = days_to_run(schedule).await?;

    add_missing(schedule, &mut wanted).await
}

/// Delete a schedule and the departures nobody has decided about. The others stay, without a schedule.
pub async fn delete(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let schedule = lock(id).await?;
        let before = Snapshot::of(&schedule).await?;

        for departure in replaceable(&schedule).await? {
            departure.delete().await?;
        }

        audit::deleted(actor, AuditAction::ScheduleDeleted, &before).await?;
        schedule.delete().await?;

        Ok(())
    })
    .await
}

/// Upcoming departures of a schedule that a change may rewrite or remove. One that was ever booked, or that guests were
/// asked to move to, stays as it is.
async fn replaceable(schedule: &DepartureSchedule) -> laravel::Result<Vec<Departure>> {
    let departures = Departure::query()
        .filter(
            Departure::departure_schedule_id.eq(schedule.id)
                & Departure::departs_on.ge(philippine_time::today()?)
                & Departure::status.eq(DepartureStatus::Scheduled),
        )
        .order_by(Departure::id.asc())
        .lock_for_update()
        .get()
        .await?;
    // Asked after the lock, so a booking that was being made meanwhile is seen...
    let booked: Vec<u64> = Booking::query()
        .filter(Booking::departure_id.is_in(departures.iter().map(|departure| departure.id)))
        .get()
        .await?
        .iter()
        .map(|booking| booking.departure_id)
        .collect();
    let offered: Vec<u64> = DateChange::query()
        .filter(DateChange::new_departure_id.is_in(departures.iter().map(|departure| departure.id)))
        .get()
        .await?
        .iter()
        .filter_map(|change| change.new_departure_id)
        .collect();
    let mut to_come = Vec::new();

    for departure in departures {
        if !departure.has_left()? && !booked.contains(&departure.id) && !offered.contains(&departure.id) {
            to_come.push(departure);
        }
    }

    Ok(to_come)
}

async fn days_to_run(schedule: &DepartureSchedule) -> laravel::Result<BTreeSet<Date>> {
    let first = schedule.starts_on.max(philippine_time::today()?);
    let blackouts = BlackoutDate::query()
        .filter(BlackoutDate::starts_on.le(schedule.ends_on) & BlackoutDate::ends_on.ge(first))
        .get()
        .await?;
    let zone = TourPackage::find_or_fail(schedule.tour_package_id).await?.time_zone;
    let now = laravel::now().timestamp();
    let mut days = BTreeSet::new();

    for day in first
        .series(1.day())
        .take_while(|day| *day <= schedule.ends_on)
        .filter(|day| schedule.runs_on(*day) && !blackouts.iter().any(|blackout| blackout.covers(*day)))
    {
        if time_zones::moment(&zone, day, &schedule.departure_time)? > now {
            days.insert(day);
        }
    }

    Ok(days)
}

/// A date that already has a departure of this schedule is skipped, even a cancelled one, so cancelling lasts.
async fn add_missing(schedule: &DepartureSchedule, wanted: &mut BTreeSet<Date>) -> laravel::Result<usize> {
    let existing = Departure::query()
        .filter(Departure::departure_schedule_id.eq(schedule.id))
        .pluck(Departure::departs_on)
        .await?;

    for day in existing {
        wanted.remove(&day);
    }

    if wanted.is_empty() {
        return Ok(0);
    }

    let rows = wanted.iter().map(|day| {
        row!(Departure {
            tour_package_id: schedule.tour_package_id,
            departure_schedule_id: schedule.id,
            status: DepartureStatus::Scheduled,
            departs_on: *day,
            departure_time: schedule.departure_time.clone(),
            min_pax: schedule.min_pax,
            capacity: schedule.capacity,
            decision_on: schedule.decision_on(*day),
        })
    });

    Departure::insert(rows).await?;

    Ok(wanted.len())
}
