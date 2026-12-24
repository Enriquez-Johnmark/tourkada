use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit::{self, Auditable};
use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::{atomically, boats, bookings, departures, move_requests, seats};
use crate::mail::{long_day, long_moment};
use crate::models::{
    Answer, AuditAction, Booking, DateChange, DateChangeAnswer, DateChangeStatus, Departure, DepartureStatus, Guest,
    GuestEmailKind, SeatState, User,
};
use crate::philippine_time;

/// How long guests have to answer, unless the Manager sets another deadline.
pub const ANSWER_HOURS: i64 = 72;

/// How long the seats of a booking nobody confirmed are held after it moved.
const HOLD_HOURS: i64 = 24;

/// How long the office has to call whoever didn't answer, when the trip was cancelled at the last moment.
const CALL_HOURS: i64 = 24;

/// What a guest wants after the company changed or cancelled their trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Accept,
    OtherDate(u64),
    /// The same boat on another day, for a group that had it to itself.
    OtherDay(Date),
    Refund,
}

/// Ask every booking of a departure to move to another one, and hold the seats there until each has answered.
pub async fn propose(
    actor: &User,
    departure_id: u64,
    new_departure_id: u64,
    reason: &str,
    answer_by: Option<Timestamp>,
) -> laravel::Result<()> {
    atomically(async || {
        if departure_id == new_departure_id {
            invalid!(new_departure_id => "Choose another departure.");
        }

        let [mut from, to] = lock_two(departure_id, new_departure_id).await?;

        if !from.takes_bookings()? {
            invalid!(status => "The guests of this departure can't be asked to move now.");
        }

        if from.boat_id.is_some() {
            invalid!(status => "This group has a boat to itself. Move the trip to another day instead.");
        }

        if to.tour_package_id != from.tour_package_id || to.boat_id.is_some() || !to.takes_bookings()? {
            invalid!(new_departure_id => "Choose an upcoming departure of the same package that takes bookings.");
        }

        if is_target(from.id).await? {
            invalid!(status => "Guests of another departure were asked to move here. Withdraw that date change first.");
        }

        let leaves = from.leaves_at()?;
        let now = laravel::now().timestamp();

        if answer_by.is_some_and(|until| until <= now || until > leaves) {
            invalid!(answer_by => "Choose a time that is still to come, and before this trip leaves.");
        }

        let answer_by = answer_by.unwrap_or(now + ANSWER_HOURS.hours()).min(leaves);
        let bookings = with_seats(from.id).await?;
        let guests: usize = bookings.iter().map(|booking| active_guests(booking).len()).sum();

        if guests == 0 {
            invalid!(status => "Nobody has a seat on this departure, so you can cancel it instead.");
        }

        seats::reserve(&to, guests, None).await?;

        let change = create!(DateChange {
            departure_id: from.id,
            new_departure_id: to.id,
            reason: reason,
            answer_by: answer_by,
            created_by: actor.id,
        })
        .await?;
        update!(from { is_moving: true }).await?;
        audit::changed(
            Some(actor),
            AuditAction::DateChangeProposed,
            &from,
            None,
            json!({
                "new_date": to.audit_label(),
                "reason": reason,
                "answer_by": answer_by,
                "bookings": bookings.len(),
            }),
        )
        .await?;

        let message = format!(
            "We need to move your trip from {} to {}.\n\nReason: {reason}\n\nPlease tell us before {} whether the new \
             date suits you. It costs nothing extra. If it doesn't, you can choose another date or a full refund. \
             Your seats on the new date are held until then.",
            long_day(from.departs_on),
            long_day(to.departs_on),
            long_moment(answer_by)?,
        );
        let subject = format!("Can your trip move to {}?", long_day(to.departs_on));
        ask(
            actor,
            &change,
            &bookings,
            GuestEmailKind::DateChange,
            &subject,
            &message,
        )
        .await?;

        hold_until(&bookings, leaves).await
    })
    .await
}

/// Ask the bookings of a departure that was just cancelled what they want. Call it in the same transaction, with the
/// departure locked.
pub async fn ask_after_cancellation(actor: &User, departure: &Departure, reason: &str) -> laravel::Result<()> {
    take_back_offers(actor, departure, reason).await?;

    if let Some(change) = open(departure.id).await? {
        close(change, DateChangeStatus::Withdrawn).await?;
    }

    let bookings = with_seats(departure.id).await?;

    if bookings.is_empty() {
        return Ok(());
    }

    let leaves = departure.leaves_at()?;
    let answer_by = laravel::now().timestamp() + ANSWER_HOURS.hours();
    let change = create!(DateChange {
        departure_id: departure.id,
        reason: reason,
        answer_by: answer_by,
        created_by: actor.id,
    })
    .await?;
    let message = format!(
        "We're sorry. Your trip on {} is cancelled.\n\nReason: {reason}\n\nYou can choose another date at no extra \
         cost, or a full refund. If we don't hear from you before {}, we cancel your booking with a full refund.",
        long_day(departure.departs_on),
        long_moment(answer_by.max(leaves))?,
    );
    let subject = format!("Your trip on {} is cancelled", long_day(departure.departs_on));
    ask(
        actor,
        &change,
        &bookings,
        GuestEmailKind::DepartureCancelled,
        &subject,
        &message,
    )
    .await?;

    hold_until(&bookings, gives_up_at(answer_by, leaves)).await
}

/// When a booking without an answer is cancelled: when its trip would have left. After a late cancellation that is too
/// soon, so then the guests get their time to answer, and the office a day to call them.
pub fn gives_up_at(answer_by: Timestamp, leaves: Timestamp) -> Timestamp {
    if answer_by > leaves {
        answer_by + CALL_HOURS.hours()
    } else {
        leaves
    }
}

/// This departure was offered to the guests of another one. They can still choose another date or a refund.
async fn take_back_offers(actor: &User, departure: &Departure, reason: &str) -> laravel::Result<()> {
    let changes = DateChange::query()
        .with((
            DateChange::departure,
            DateChange::answers.with(DateChangeAnswer::booking.with((Booking::guests, Booking::agent))),
        ))
        .filter(DateChange::new_departure_id.eq(departure.id) & DateChange::status.eq(DateChangeStatus::Open))
        .get()
        .await?;

    for change in changes {
        let subject = format!("The new date {} is no longer possible", long_day(departure.departs_on));
        let message = format!(
            "We asked you to move your trip from {} to {}. We're sorry, but the new date is cancelled too.\n\n\
             Reason: {reason}\n\nPlease choose another date at no extra cost, or a full refund.",
            long_day(change.departure.departs_on),
            long_day(departure.departs_on),
        );

        for answer in change.answers.iter().filter(|answer| answer.answer == Answer::Waiting) {
            send(
                Some(actor),
                &answer.booking,
                GuestEmailKind::DateChange,
                subject.clone(),
                &message,
            )
            .await?;
        }

        let mut change = change.without_relations();
        update!(change {
            new_departure_id: None::<u64>
        })
        .await?;
    }

    Ok(())
}

/// A seat that nobody confirmed stays held while its guest has a question to answer.
async fn hold_until(bookings: &[Booking], until: Timestamp) -> laravel::Result<()> {
    for guest in bookings
        .iter()
        .flat_map(active_guests)
        .filter(|guest| guest.confirmed_at.is_none())
    {
        let mut guest = guest.clone();
        update!(guest { held_until: until }).await?;
    }

    Ok(())
}

async fn ask(
    actor: &User,
    change: &DateChange,
    bookings: &[Booking],
    kind: GuestEmailKind,
    subject: &str,
    message: &str,
) -> laravel::Result<()> {
    for booking in bookings {
        create!(DateChangeAnswer {
            date_change_id: change.id,
            booking_id: booking.id
        })
        .await?;
        send(Some(actor), booking, kind, subject.to_owned(), message).await?;
    }

    Ok(())
}

/// Do what a guest chose. `actor` is the Manager who took the answer by phone, or nobody when the guest used the link.
pub async fn answer(actor: Option<&User>, answer_id: u64, choice: Choice) -> laravel::Result<Booking> {
    atomically(async || {
        let waiting = find_waiting(answer_id).await?;
        let change = &waiting.date_change;
        let target = match choice {
            Choice::Accept => change.new_departure_id,
            Choice::OtherDate(id) => Some(id),
            Choice::OtherDay(_) | Choice::Refund => None,
        };

        if choice == Choice::Accept && target.is_none() {
            invalid!(choice => "The date you were offered is no longer possible. Choose another one, or a refund.");
        }

        // Every departure in this change is locked in one order, so two answers never wait for each other...
        let locked = lock(&[Some(change.departure_id), change.new_departure_id, target]).await?;
        let find_locked = |id: u64| locked.iter().find(|departure| departure.id == id);
        let from = find_locked(change.departure_id).or_abort(404)?;
        let booking = bookings::lock_on(waiting.booking_id, from.id).await?;
        let waiting = find_waiting(answer_id).await?;

        let again = match choice {
            Choice::OtherDay(day) => Some(boats::again_on(from, day).await?),
            _ => None,
        };
        let given = match (choice, target) {
            (Choice::OtherDay(_), _) if let Some(to) = &again => {
                move_booking(actor, &booking, from, to).await?;

                Answer::OtherDate
            }
            (Choice::Refund, _) | (_, None) => {
                bookings::cancel_free(actor, &booking, &change.reason).await?;
                send(
                    actor,
                    &booking,
                    GuestEmailKind::Refund,
                    "Your booking is cancelled".to_owned(),
                    "As you asked, your booking is cancelled. There is no cancellation fee, and everything you paid \
                     is refunded. We'll contact you about it.",
                )
                .await?;

                Answer::Refund
            }
            (_, Some(id)) => {
                let to = find_locked(id).or_abort(404)?;
                let is_other = Some(to.id) != change.new_departure_id;

                if to.id == from.id
                    || to.tour_package_id != from.tour_package_id
                    || to.boat_id.is_some()
                    || from.boat_id.is_some()
                    || !to.takes_bookings()?
                {
                    invalid!(choice => "This date is no longer available. Choose another one.");
                }

                if is_other {
                    seats::reserve(to, active_guests(&booking).len(), None).await?;
                }

                move_booking(actor, &booking, from, to).await?;

                if is_other { Answer::OtherDate } else { Answer::Accepted }
            }
        };

        record(actor, waiting, given).await?;
        finish_if_answered(actor, change.id).await?;

        Ok(booking)
    })
    .await
}

/// Take the question back while nobody has moved.
pub async fn withdraw(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let change = DateChange::find(id).await?.or_abort(404)?;
        let mut from = departures::lock(change.departure_id).await?;
        let change = DateChange::query()
            .with(DateChange::answers)
            .filter(DateChange::id.eq(id))
            .first_or_fail()
            .await?;

        if change.status != DateChangeStatus::Open || from.status == DepartureStatus::Cancelled {
            invalid!(status => "This date change can't be withdrawn any more.");
        }

        if change.answers.iter().any(|answer| answer.answer.moved()) {
            invalid!(status => "Someone has already moved, so this can't be withdrawn. Wait for the other answers.");
        }

        let waiting: Vec<u64> = change
            .answers
            .iter()
            .filter(|answer| answer.answer == Answer::Waiting)
            .map(|answer| answer.booking_id)
            .collect();
        close(change.without_relations(), DateChangeStatus::Withdrawn).await?;
        update!(from { is_moving: false }).await?;
        audit::changed(Some(actor), AuditAction::DateChangeWithdrawn, &from, None, json!({})).await?;

        let mut bookings = with_seats(from.id).await?;
        bookings.retain(|booking| waiting.contains(&booking.id));
        hold_until(&bookings, usual_hold(&from)?).await?;

        for booking in &bookings {
            send(
                Some(actor),
                booking,
                GuestEmailKind::DateKept,
                format!("Your trip stays on {}", long_day(from.departs_on)),
                "We asked you to move to another date. That is no longer needed, so your trip runs on its original \
                 date. You don't have to do anything.",
            )
            .await?;
        }

        Ok(())
    })
    .await
}

/// A booking that nobody is on any more has nothing to answer. Call it after cancelling guests.
pub async fn settle(actor: Option<&User>, booking_id: u64) -> laravel::Result<()> {
    let Some(waiting) = waiting_for(booking_id).await? else {
        return Ok(());
    };
    let is_empty = !Booking::query()
        .filter(Booking::id.eq(booking_id) & Booking::with_guests_left())
        .exists()
        .await?;

    if is_empty {
        let change_id = waiting.date_change_id;
        record(actor, waiting, Answer::Cancelled).await?;
        finish_if_answered(actor, change_id).await?;
    }

    Ok(())
}

/// The time is over (`gives_up_at`), so everyone who never answered is cancelled with a full refund.
pub async fn give_up(id: u64) -> laravel::Result<()> {
    atomically(async || {
        let change = DateChange::query()
            .with(DateChange::answers)
            .filter(DateChange::id.eq(id) & DateChange::status.eq(DateChangeStatus::Open))
            .first_or_fail()
            .await?;
        departures::lock(change.departure_id).await?;

        for answer in change.answers.iter().filter(|answer| answer.answer == Answer::Waiting) {
            let booking = bookings::lock_on(answer.booking_id, change.departure_id).await?;
            bookings::cancel_free(None, &booking, "No answer about the new date before the trip").await?;
            send(
                None,
                &booking,
                GuestEmailKind::Refund,
                "Your booking is cancelled".to_owned(),
                "We asked you about another date for your trip and didn't hear from you, so your booking is \
                 cancelled. There is no cancellation fee, and everything you paid is refunded. We'll contact you \
                 about it.",
            )
            .await?;
            record(None, answer.clone(), Answer::NoAnswer).await?;
        }

        finish_if_answered(None, id).await
    })
    .await
}

/// The question a booking still has to answer.
pub async fn waiting_for(booking_id: u64) -> laravel::Result<Option<DateChangeAnswer>> {
    DateChangeAnswer::query()
        .with(DateChangeAnswer::date_change.with(DateChange::new_departure))
        .filter(DateChangeAnswer::booking_id.eq(booking_id) & DateChangeAnswer::answer.eq(Answer::Waiting))
        .first()
        .await
}

/// Other dates of the same package with at least this many seats, and how many each has.
pub async fn other_dates(
    from: &Departure,
    offered: Option<u64>,
    seats_needed: usize,
) -> laravel::Result<Vec<(Departure, i64)>> {
    // A group with a boat to itself has free days instead, and its price is another one...
    if from.boat_id.is_some() {
        return Ok(Vec::new());
    }

    let departures = Departure::query()
        .with(Departure::tour_package)
        .filter(
            Departure::tour_package_id.eq(from.tour_package_id)
                & Departure::boat_id.is_null()
                & Departure::departs_on.ge(philippine_time::today()?)
                & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed])
                & Departure::id.is_not_in([from.id].into_iter().chain(offered)),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .get()
        .await?;
    let ids: Vec<u64> = departures.iter().map(|departure| departure.id).collect();
    let taken = seats::taken(&ids).await?;
    let needed = i64::try_from(seats_needed)?;
    let mut open = Vec::new();

    for departure in departures {
        let left = i64::from(departure.capacity) - taken.get(&departure.id).copied().unwrap_or_default().total();

        if left >= needed && departure.takes_bookings()? {
            open.push((departure, left));
        }
    }

    Ok(open)
}

/// Guests whose seat counts now. Needs the guests.
pub fn active_guests(booking: &Booking) -> Vec<&Guest> {
    let now = laravel::now().timestamp();

    booking
        .guests
        .iter()
        .filter(|guest| matches!(guest.state_at(now), SeatState::Confirmed | SeatState::Held))
        .collect()
}

pub async fn open(departure_id: u64) -> laravel::Result<Option<DateChange>> {
    DateChange::query()
        .filter(DateChange::departure_id.eq(departure_id) & DateChange::status.eq(DateChangeStatus::Open))
        .first()
        .await
}

async fn is_target(departure_id: u64) -> laravel::Result<bool> {
    DateChange::query()
        .filter(DateChange::new_departure_id.eq(departure_id) & DateChange::status.eq(DateChangeStatus::Open))
        .exists()
        .await
}

async fn with_seats(departure_id: u64) -> laravel::Result<Vec<Booking>> {
    let mut bookings = guest_emails::bookings_on(departure_id).await?;
    bookings.retain(|booking| !active_guests(booking).is_empty());

    Ok(bookings)
}

/// Move a booking with its price and terms. The seats must already be reserved.
async fn move_booking(
    actor: Option<&User>,
    booking: &Booking,
    from: &Departure,
    to: &Departure,
) -> laravel::Result<()> {
    let mut moved = booking.clone();
    update!(moved { departure_id: to.id }).await?;

    hold_usual_time(booking, to).await?;
    move_requests::drop_pending(booking.id).await?;

    audit::changed(
        actor,
        AuditAction::BookingMoved,
        booking,
        Some(json!({ "departure": from.audit_label() })),
        json!({ "departure": to.audit_label() }),
    )
    .await?;
    send(
        actor,
        booking,
        GuestEmailKind::Moved,
        format!("Your trip is now on {}", long_day(to.departs_on)),
        "Your booking has moved, at no extra cost. Here are the new details.",
    )
    .await
}

/// Hold the seats of guests nobody confirmed, after their booking moved to this departure. Needs the guests as they
/// were before.
pub async fn hold_usual_time(booking: &Booking, to: &Departure) -> laravel::Result<()> {
    hold_until(std::slice::from_ref(booking), usual_hold(to)?).await
}

/// When a hold runs out that starts now.
fn usual_hold(departure: &Departure) -> laravel::Result<Timestamp> {
    Ok((laravel::now().timestamp() + HOLD_HOURS.hours()).min(departure.booking_cutoff()?))
}

async fn send(
    actor: Option<&User>,
    booking: &Booking,
    kind: GuestEmailKind,
    subject: String,
    message: &str,
) -> laravel::Result<()> {
    let email = NewEmail {
        kind,
        subject,
        message: message.to_owned(),
        once_key: None,
    };
    guest_emails::queue(actor, booking, email).await?;

    Ok(())
}

async fn record(actor: Option<&User>, mut waiting: DateChangeAnswer, answer: Answer) -> laravel::Result<()> {
    update!(waiting {
        answer: answer,
        answered_at: laravel::now(),
        answered_by: actor.map(|actor| actor.id),
    })
    .await
}

/// Once every booking has answered, the departure is over: moved if anyone went to another date, or else cancelled.
async fn finish_if_answered(actor: Option<&User>, id: u64) -> laravel::Result<()> {
    let mut change = DateChange::query()
        .with((DateChange::answers, DateChange::departure.with(Departure::tour_package)))
        .filter(DateChange::id.eq(id))
        .first_or_fail()
        .await?;

    if change.answers.iter().any(|answer| answer.answer == Answer::Waiting) {
        return Ok(());
    }

    let mut departure = (*change.departure).clone();
    let moved = change.answers.iter().any(|answer| answer.answer.moved());
    update!(change {
        status: DateChangeStatus::Finished
    })
    .await?;

    if departure.status.is_final() {
        return Ok(());
    }

    let before = departure.status;

    if moved {
        update!(departure {
            is_moving: false,
            status: DepartureStatus::Moved
        })
        .await?;
    } else {
        update!(departure {
            is_moving: false,
            status: DepartureStatus::Cancelled,
            cancellation_reason: change.reason.clone(),
        })
        .await?;
    }

    let action = if moved {
        AuditAction::DepartureMoved
    } else {
        AuditAction::DepartureCancelled
    };
    audit::changed(
        actor,
        action,
        &departure,
        Some(json!({ "status": before })),
        json!({ "status": departure.status }),
    )
    .await
}

/// End a question without an answer from those who still wait.
async fn close(mut change: DateChange, status: DateChangeStatus) -> laravel::Result<()> {
    let waiting = DateChangeAnswer::query()
        .filter(DateChangeAnswer::date_change_id.eq(change.id) & DateChangeAnswer::answer.eq(Answer::Waiting))
        .get()
        .await?;

    for answer in waiting {
        record(None, answer, Answer::Withdrawn).await?;
    }

    update!(change { status: status }).await
}

async fn find_waiting(answer_id: u64) -> laravel::Result<DateChangeAnswer> {
    let answer = DateChangeAnswer::query()
        .with(DateChangeAnswer::date_change)
        .filter(DateChangeAnswer::id.eq(answer_id))
        .first()
        .await?
        .or_abort(404)?;

    if answer.answer != Answer::Waiting {
        invalid!(choice => "This question already has an answer.");
    }

    Ok(answer)
}

async fn lock_two(first: u64, second: u64) -> laravel::Result<[Departure; 2]> {
    let locked = lock(&[Some(first), Some(second)]).await?;
    let find = |id: u64| {
        locked
            .iter()
            .find(|departure| departure.id == id)
            .cloned()
            .or_abort(404)
    };

    Ok([find(first)?, find(second)?])
}

/// Lock several departures, always from the lowest ID up, and load their packages.
pub async fn lock(ids: &[Option<u64>]) -> laravel::Result<Vec<Departure>> {
    Departure::query()
        .with(Departure::tour_package)
        .filter(Departure::id.is_in(ids.iter().copied().flatten()))
        .order_by(Departure::id.asc())
        .lock_for_update()
        .get()
        .await
}
