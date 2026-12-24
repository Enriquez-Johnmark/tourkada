use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::move_requests;
use crate::http::handlers::public::my_bookings::{self, fees, limit_requests, refuse_past, verified};

#[laravel::input]
#[validate(anyone)]
pub struct MoveForm {
    #[validate(required.message("Choose a date."))]
    departure_id: u64,
    #[validate(max_length(500))]
    note: Option<String>,
}

pub async fn create(session: Session) -> laravel::Result<Page> {
    let booking = verified(&session).await?.or_abort(403)?;
    let choices: Vec<Value> = if booking.departure.takes_bookings()? {
        move_requests::choices(&booking, &booking.departure)
            .await?
            .into_iter()
            .map(|(departure, seats_left, total)| {
                json!({
                    "id": departure.id,
                    "departs_on": departure.departs_on,
                    "last_day": departure.last_day(),
                    "departure_time": departure.departure_time,
                    "time_zone": departure.time_zone,
                    "seats_left": seats_left,
                    "total_centavos": total,
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "public/MyMove",
        props! {
            "reference" => &booking.reference,
            "trip" => my_bookings::trip(&booking.departure),
            "total_centavos" => booking.total(),
            "fee_centavos" => fees(&booking).await?.values().sum::<i64>(),
            "choices" => choices,
        },
    ))
}

pub async fn store(session: Session, Valid(form): Valid<MoveForm>) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    refuse_past(&booking)?;
    limit_requests(&booking).await?;
    move_requests::ask(booking.id, form.departure_id, form.note.as_deref()).await?;
    inertia::flash(
        "toast",
        "We have your request. Your seats stay as they are until we answer.",
    )?;

    Ok(redirect!(my_bookings::show))
}

pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    move_requests::withdraw(booking.id).await?;
    inertia::flash("toast", "Request withdrawn. Your trip stays on its date.")?;

    Ok(redirect!(my_bookings::show))
}
