use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::date_changes::{self, active_guests};
use crate::actions::{guest_emails, seats};
use crate::http::handlers::bookings::philippine_moment;
use crate::http::handlers::date_changes::{other_days, when};
use crate::models::{
    Booking, DateChange, DateChangeAnswer, DateChangeStatus, Departure, DepartureStatus, Guest, GuestEmail,
    GuestEmailKind, GuestEmailStatus, PortalPolicy, User,
};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct DateChangeForm {
    #[validate(required, label = "new date")]
    new_departure_id: u64,
    #[validate(required, max_length(500))]
    reason: String,
    #[validate(date_format("%Y-%m-%dT%H:%M"), label = "deadline")]
    answer_by: Option<String>,
}

/// Ask the guests of a departure to move, or see what they answered.
pub async fn show(mut departure: Departure) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;

    let change = DateChange::query()
        .with((
            DateChange::new_departure,
            DateChange::answers.with((
                DateChangeAnswer::staff_member,
                DateChangeAnswer::booking.with((Booking::guests, Booking::agent, Booking::departure)),
            )),
        ))
        .filter(DateChange::departure_id.eq(departure.id))
        .order_by(DateChange::id.desc())
        .first()
        .await?;
    let taken = seats::taken_on(&departure).await?;

    Ok(inertia::render(
        "departures/DateChange",
        props! {
            "dates" => dates(&departure, change.as_ref()).await?,
            "change" => match &change {
                Some(change) => Some(json!({
                    "status": change.status,
                    "reason": change.reason,
                    "answer_by": change.answer_by,
                    "offer": change.new_departure.as_ref().map(when),
                    "can_withdraw": change.status == DateChangeStatus::Open
                        && departure.status != DepartureStatus::Cancelled
                        && !change.answers.iter().any(|answer| answer.answer.moved()),
                    "answers": answers(change).await?,
                })),
                None => None,
            },
            "can_ask" => departure.boat_id.is_none() && departure.takes_bookings()? && taken.total() > 0,
            "seats" => taken,
            "unreachable" => unreachable(departure.id).await?,
            "departure" => departure,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<DateChangeForm>,
) -> laravel::Result<Redirect> {
    let answer_by = form.answer_by.as_deref().map(philippine_moment).transpose()?;
    date_changes::propose(&actor, departure.id, form.new_departure_id, &form.reason, answer_by).await?;
    inertia::flash("toast", "The guests are asked. Their seats on the new date are held.")?;

    Ok(redirect!(show, &departure))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, departure: Departure) -> laravel::Result<Redirect> {
    let Some(change) = date_changes::open(departure.id).await? else {
        invalid!(status => "There is no date change to withdraw.");
    };
    date_changes::withdraw(&actor, change.id).await?;
    inertia::flash("toast", "The date change is withdrawn, and the guests are told.")?;

    Ok(redirect!(show, &departure))
}

/// Other departures of the package that take bookings, with their free seats.
async fn dates(departure: &Departure, change: Option<&DateChange>) -> laravel::Result<Vec<Value>> {
    let offered = change
        .filter(|change| change.status == DateChangeStatus::Open)
        .and_then(|change| change.new_departure_id);

    if departure.boat_id.is_some() {
        return other_days(departure).await;
    }

    Ok(date_changes::other_dates(departure, offered, 1)
        .await?
        .iter()
        .map(|(other, left)| {
            let mut date = when(other);
            date["seats_left"] = (*left).into();
            date["status"] = json!(other.status);

            date
        })
        .collect())
}

/// Bookings with a seat but no address, so someone has to call them.
async fn unreachable(departure_id: u64) -> laravel::Result<usize> {
    Ok(guest_emails::bookings_on(departure_id)
        .await?
        .iter()
        .filter(|booking| !active_guests(booking).is_empty() && guest_emails::recipient(booking).is_none())
        .count())
}

async fn answers(change: &DateChange) -> laravel::Result<Vec<Value>> {
    let ids = change.answers.iter().map(|answer| answer.booking_id);
    let failed: HashMap<u64, bool> = GuestEmail::query()
        .filter(
            GuestEmail::booking_id.is_in(ids)
                & GuestEmail::created_at.ge(change.created_at)
                & GuestEmail::kind.is_in([GuestEmailKind::DateChange, GuestEmailKind::DepartureCancelled]),
        )
        .order_by(GuestEmail::id.asc())
        .get()
        .await?
        .iter()
        .map(|email| (email.booking_id, email.status == GuestEmailStatus::Failed))
        .collect();
    let mut answers: Vec<&DateChangeAnswer> = change.answers.iter().collect();
    answers.sort_by_key(|answer| answer.id);
    let now = laravel::now().timestamp();

    Ok(answers
        .into_iter()
        .map(|answer| {
            let booking = &answer.booking;
            let lead = booking.guests.iter().find(|guest| guest.is_lead);

            json!({
                "id": answer.id,
                "booking_id": booking.id,
                "reference": booking.reference,
                "lead_guest": lead.and_then(Guest::name),
                "contact_number": lead.and_then(|lead| lead.contact_number.as_ref()),
                "email": guest_emails::recipient(booking),
                "email_failed": failed.get(&booking.id).copied().unwrap_or_default(),
                "guests": active_guests(booking).len(),
                "answer": answer.answer,
                "is_late": change.answer_by <= now,
                "moved_to": answer.answer.moved().then(|| when(&booking.departure)),
                "answered_at": answer.answered_at,
                "answered_by": answer.staff_member.as_ref().map(|user| &user.name),
            })
        })
        .collect())
}
