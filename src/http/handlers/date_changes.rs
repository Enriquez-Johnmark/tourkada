use laravel::context;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{ValidRequest, invalid};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::date_changes::{self, Choice};
use crate::actions::{audit, boats, rides};
use crate::models::{Answer, Booking, DateChangeAnswer, Departure};
use crate::tenancy;

/// How many free days of a boat or a van someone chooses from.
const DAYS_TO_CHOOSE_FROM: usize = 60;

/// The three things a guest can choose, as the form sends them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ChoiceName {
    Accept,
    OtherDate,
    Refund,
}

#[laravel::input]
#[validate(anyone)]
pub struct AnswerForm {
    #[validate(required)]
    choice: ChoiceName,
    departure_id: Option<u64>,
    /// For a group on a boat, which has free days instead of departures.
    day: Option<Date>,
}

impl AnswerForm {
    pub fn choice(&self) -> laravel::Result<Choice> {
        Ok(match (self.choice, self.departure_id, self.day) {
            (ChoiceName::Accept, ..) => Choice::Accept,
            (ChoiceName::Refund, ..) => Choice::Refund,
            (ChoiceName::OtherDate, Some(id), _) => Choice::OtherDate(id),
            (ChoiceName::OtherDate, None, Some(day)) => Choice::OtherDay(day),
            (ChoiceName::OtherDate, None, None) => invalid!(departure_id => "Choose a date."),
        })
    }
}

/// The page a guest opens from their email. Whoever has the link can answer, so it shows no names or phone numbers.
pub async fn show(Params((_, id)): Params<(String, u64)>, request: Request) -> laravel::Result<Page> {
    let answer = DateChangeAnswer::query()
        .with((
            DateChangeAnswer::date_change,
            DateChangeAnswer::booking.with((Booking::guests, Booking::departure.with(Departure::tour_package))),
        ))
        .filter(DateChangeAnswer::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;
    let change = &answer.date_change;
    let booking = &answer.booking;
    let company = tenancy::company().await?;
    let is_waiting = answer.answer == Answer::Waiting;
    let offer = match change.new_departure_id {
        Some(id) => Departure::find(id).await?,
        None => None,
    };
    let other_dates = if is_waiting {
        date_changes::other_dates(
            &booking.departure,
            change.new_departure_id,
            date_changes::active_guests(booking).len(),
        )
        .await?
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "public/DateChange",
        props! {
            "action" => request.full_url(),
            "answer" => answer.answer,
            "company" => json!({
                "contact_email": company.contact_email,
                "contact_phone": company.contact_phone,
            }),
            "reference" => &booking.reference,
            "title" => &booking.departure.tour_package.title,
            "guests" => date_changes::active_guests(booking).len(),
            "trip" => when(&booking.departure),
            "offer" => offer.as_ref().map(when),
            "reason" => &change.reason,
            "answer_by" => change.answer_by,
            "other_dates" => other_dates
                .iter()
                .filter(|(departure, _)| !departure.is_private)
                .map(|(departure, _)| when(departure))
                .chain(if is_waiting { other_days(&booking.departure).await? } else { Vec::new() })
                .collect::<Vec<_>>(),
        },
    ))
}

pub async fn update(
    Params((_, id)): Params<(String, u64)>,
    input: ValidRequest<AnswerForm>,
) -> laravel::Result<Redirect> {
    context::add_hidden(audit::CUSTOMER, true);
    date_changes::answer(None, id, input.choice()?).await?;

    Ok(Redirect::to(input.request().full_url()))
}

pub fn when(departure: &Departure) -> Value {
    json!({ "id": departure.id, "departs_on": departure.departs_on, "departure_time": departure.departure_time, "time_zone": departure.time_zone })
}

/// The next free days of a group's boat or van, as `when` shows a departure. Needs the package.
pub async fn other_days(departure: &Departure) -> laravel::Result<Vec<Value>> {
    let days = match departure.boat_id {
        None => return Ok(Vec::new()),
        Some(_) if departure.is_ride() => rides::free_days(departure).await?,
        Some(boat_id) => boats::free_days(boat_id, &departure.tour_package).await?,
    };

    Ok(days
        .into_iter()
        .filter(|day| *day != departure.departs_on)
        .take(DAYS_TO_CHOOSE_FROM)
        .map(|day| {
            json!({
                "id": null,
                "departs_on": day,
                "departure_time": departure.departure_time,
                "time_zone": departure.time_zone,
            })
        })
        .collect())
}

/// What a booking's own page says about the question it has to answer.
pub fn question(answer: &DateChangeAnswer) -> Value {
    let change = &answer.date_change;

    json!({
        "offer": change.new_departure.as_ref().map(when),
        "answer_by": change.answer_by,
        "reason": change.reason,
    })
}
