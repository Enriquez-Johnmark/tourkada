use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::{boats, date_changes, seats};
use crate::mail::{StaffAlert, long_day};
use crate::models::{Answer, DateChange, DateChangeAnswer, DateChangeStatus, Departure, DepartureStatus, Role, User};
use crate::philippine_time;

/// What the current company's Managers have to know today. Each thing is said once.
pub async fn check() -> laravel::Result<()> {
    give_up_on_departed().await?;
    boats::clear_empty().await?;
    ask_for_decisions().await?;
    report_silence().await
}

/// A departure is on its decision date and below its minimum (BR-6).
async fn ask_for_decisions() -> laravel::Result<()> {
    let today = philippine_time::today()?;
    let departures = Departure::query()
        .with(Departure::tour_package)
        .filter(
            Departure::status.eq(DepartureStatus::Scheduled)
                & Departure::decision_on.le(today)
                & Departure::departs_on.ge(today)
                & Departure::boat_id.is_null()
                & Departure::decision_alerted_at.is_null(),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let ids: Vec<u64> = departures.iter().map(|departure| departure.id).collect();
    let taken = seats::taken(&ids).await?;
    let mut undecided = Vec::new();

    for departure in &departures {
        let confirmed = taken.get(&departure.id).map_or(0, |taken| taken.confirmed);

        if departure.needs_decision(confirmed)? {
            undecided.push((
                departure,
                format!("{confirmed} of at least {} guests confirmed", departure.min_pax),
            ));
        }
    }

    if undecided.is_empty() {
        return Ok(());
    }

    tell_managers(
        "Decide whether these trips run",
        "These trips are on their decision date and don't have enough confirmed guests yet.\n\nFor each one, confirm it \
         anyway, move its guests to another date, or cancel it.",
        &undecided,
    )
    .await?;

    for (departure, _) in undecided {
        let mut departure = departure.clone();
        update!(departure {
            decision_alerted_at: laravel::now()
        })
        .await?;
    }

    Ok(())
}

/// The deadline of a date change passed without an answer from everyone (BR-7a).
async fn report_silence() -> laravel::Result<()> {
    let changes = DateChange::query()
        .with((DateChange::departure.with(Departure::tour_package), DateChange::answers))
        .filter(
            DateChange::status.eq(DateChangeStatus::Open)
                & DateChange::answer_by.le(laravel::now().timestamp())
                & DateChange::overdue_alerted_at.is_null(),
        )
        .order_by(DateChange::id.asc())
        .get()
        .await?;

    if changes.is_empty() {
        return Ok(());
    }

    let silent: Vec<_> = changes
        .iter()
        .map(|change| {
            let problem = match waiting(&change.answers) {
                1 => "1 booking hasn't answered".to_owned(),
                count => format!("{count} bookings haven't answered"),
            };

            (&*change.departure, problem)
        })
        .collect();
    tell_managers(
        "Some guests haven't answered about their date",
        "The time to answer has passed. Call these guests and record what they choose.\n\nA booking that still has no \
         answer by its original date is cancelled with a full refund. If that date has passed, it is cancelled a day \
         from now.",
        &silent,
    )
    .await?;

    for change in changes {
        let mut change = change.without_relations();
        update!(change {
            overdue_alerted_at: laravel::now()
        })
        .await?;
    }

    Ok(())
}

async fn give_up_on_departed() -> laravel::Result<()> {
    let changes = DateChange::query()
        .with(DateChange::departure)
        .filter(
            DateChange::status.eq(DateChangeStatus::Open)
                & DateChange::departure.exists_where(Departure::departs_on.le(philippine_time::today()?)),
        )
        .order_by(DateChange::id.asc())
        .get()
        .await?;

    for change in changes {
        let departure = &change.departure;
        let leaves = departure.leaves_at()?;

        if date_changes::gives_up_at(change.answer_by, leaves) <= laravel::now().timestamp() {
            date_changes::give_up(change.id).await?;
        }
    }

    Ok(())
}

fn waiting(answers: &[DateChangeAnswer]) -> usize {
    answers.iter().filter(|answer| answer.answer == Answer::Waiting).count()
}

async fn tell_managers(subject: &str, text: &str, departures: &[(&Departure, String)]) -> laravel::Result<()> {
    let managers = User::query()
        .filter(User::suspended_at.is_null() & User::role.is_in([Role::Admin, Role::Manager]))
        .order_by(User::id.asc())
        .get()
        .await?;
    let items: Vec<(String, String)> = departures
        .iter()
        .map(|(departure, problem)| {
            (
                format!(
                    "{}, {}: {problem}",
                    departure.tour_package.title,
                    long_day(departure.departs_on)
                ),
                format!("/departures/{}/edit", departure.id),
            )
        })
        .collect();

    for manager in managers {
        mail::to(&manager)
            .queue(StaffAlert::about(subject, text, &items).await?)
            .await?;
    }

    Ok(())
}
