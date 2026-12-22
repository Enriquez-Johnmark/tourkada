use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::schedules::Snapshot;
use crate::actions::{self, audit};
use crate::http::handlers::departures::package_choices;
use crate::models::{AuditAction, DepartureSchedule, PortalPolicy, TourPackage, User};
use crate::philippine_time;

const LONGEST_DAYS: i32 = 366;

#[laravel::input(fills = DepartureSchedule)]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct ScheduleForm {
    #[validate(required, exists(TourPackage::id), label = "package")]
    tour_package_id: u64,
    #[validate(required.message("Choose at least one day."), distinct, each(between(1, 7)))]
    weekdays: Vec<i8>,
    #[validate(required, label = "first date")]
    starts_on: Date,
    #[validate(
        required,
        after_or_equal(starts_on).message("The last date can't be before the first date."),
        label = "last date"
    )]
    ends_on: Date,
    #[validate(required, date_format("%H:%M"))]
    departure_time: String,
    #[validate(required, min_value(1), max_value(1000), label = "minimum guests")]
    min_pax: i32,
    #[validate(
        required,
        gte(min_pax).message("The capacity can't be lower than the minimum number of guests."),
        max_value(1000)
    )]
    capacity: i32,
    #[validate(required, min_value(0), max_value(365), label = "decision days")]
    decision_days: i32,
}

impl ScheduleForm {
    fn check_length(&self) -> laravel::Result<()> {
        if (self.ends_on - self.starts_on).get_days() > LONGEST_DAYS {
            invalid!(ends_on => "A schedule can cover at most one year.");
        }

        Ok(())
    }
}

pub async fn index() -> laravel::Result<Page> {
    let schedules = DepartureSchedule::query()
        .with(DepartureSchedule::tour_package)
        .order_by(DepartureSchedule::ends_on.desc())
        .order_by(DepartureSchedule::id.desc())
        .paginate(25)
        .await?;

    Ok(inertia::render(
        "schedules/Index",
        props! { "schedules" => schedules, "today" => philippine_time::today()? },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "schedules/Create",
        props! { "packages" => package_choices(None).await?, "today" => philippine_time::today()? },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<ScheduleForm>,
) -> laravel::Result<Redirect> {
    form.check_length()?;

    db::transaction(async |_| {
        let schedule = create!(DepartureSchedule { ..&form }).await?;
        actions::schedules::apply(&schedule).await?;

        let after = Snapshot::of(&schedule).await?;
        audit::created(Some(&actor), AuditAction::ScheduleCreated, &after).await
    })
    .await?;

    inertia::flash("toast", "Schedule saved. Its departures are on the list.")?;

    Ok(redirect!(index))
}

pub async fn edit(mut departure_schedule: DepartureSchedule) -> laravel::Result<Page> {
    departure_schedule.load(DepartureSchedule::tour_package).await?;

    Ok(inertia::render(
        "schedules/Edit",
        props! {
            "packages" => package_choices(Some(departure_schedule.tour_package_id)).await?,
            "today" => philippine_time::today()?,
            "schedule" => departure_schedule,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure_schedule: DepartureSchedule,
    Valid(form): Valid<ScheduleForm>,
) -> laravel::Result<Redirect> {
    form.check_length()?;

    db::transaction(async |_| {
        let mut schedule = actions::schedules::lock(departure_schedule.id).await?;

        if form.tour_package_id != schedule.tour_package_id {
            invalid!(tour_package_id => "A schedule keeps its package. Create another schedule for a different one.");
        }

        let before = Snapshot::of(&schedule).await?;
        update!(schedule { ..&form }).await?;
        actions::schedules::apply(&schedule).await?;

        let after = Snapshot::of(&schedule).await?;
        audit::updated(&actor, AuditAction::ScheduleUpdated, &before, &after).await
    })
    .await?;

    inertia::flash("toast", "Schedule saved. Its upcoming departures were updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    departure_schedule: DepartureSchedule,
) -> laravel::Result<Redirect> {
    actions::schedules::delete(&actor, departure_schedule.id).await?;
    inertia::flash("toast", "The schedule was deleted.")?;

    Ok(redirect!(index))
}
