use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::bookings::guest_label;
use crate::actions::{self, cancellation_requests, office_alerts};
use crate::http::handlers::public::my_bookings::{self, fees, limit_requests, refuse_past, staying, verified};
use crate::models::SeatState;
use crate::philippine_time;

#[laravel::input]
#[validate(anyone)]
pub struct MyCancellationForm {
    #[validate(required.message("Choose who isn't coming."), label = "guests")]
    guest_ids: Vec<u64>,
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn create(session: Session) -> laravel::Result<Page> {
    let booking = verified(&session).await?.or_abort(403)?;
    let fees = fees(&booking).await?;
    let now = laravel::now().timestamp();
    let guests: Vec<Value> = staying(&booking)
        .into_iter()
        .map(|guest| {
            json!({
                "id": guest.id,
                "name": guest_label(guest),
                "is_confirmed": guest.state_at(now) == SeatState::Confirmed,
                "fee_centavos": fees[&guest.id],
            })
        })
        .collect();
    let today = philippine_time::today()?;

    Ok(inertia::render(
        "public/MyCancellation",
        props! {
            "reference" => &booking.reference,
            "trip" => my_bookings::trip(&booking.departure),
            "days_left" => today.until(booking.departure.departs_on)?.get_days(),
            "days_left_when_moved" => booking.days_left_when_moved,
            "guests" => guests,
            "terms" => json!({
                "booking_terms": None::<String>,
                "cancellation_policy": booking.cancellation_policy,
                "cancellation_fees": booking.cancellation_fees,
                "non_refundable_centavos": booking.non_refundable_centavos,
            }),
        },
    ))
}

/// A seat that nobody confirmed costs nothing, so a booking with only those ends at once. The rest is a request.
pub async fn store(session: Session, Valid(form): Valid<MyCancellationForm>) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    refuse_past(&booking)?;
    limit_requests(&booking).await?;

    let is_done = db::transaction(async |_| {
        let (departure, booking) = actions::bookings::lock(booking.id).await?;
        let staying = staying(&booking);
        let is_everyone = staying.iter().all(|guest| form.guest_ids.contains(&guest.id));

        if !is_everyone || booking.has_confirmed_guest() {
            // Boxed, because one large transaction inside another can overflow the stack...
            Box::pin(cancellation_requests::ask(None, booking.id, &form.guest_ids, &form.reason)).await?;

            return Ok(false);
        }

        Box::pin(actions::bookings::cancel(
            None,
            booking.id,
            None,
            philippine_time::today()?,
            &form.reason,
        ))
        .await?;
        office_alerts::send(
            &booking,
            &departure,
            &format!("Booking {} is cancelled", booking.reference),
            "The customer cancelled before you confirmed it. The seats are free, and there is no fee.",
        )
        .await?;

        Ok(true)
    })
    .await?;
    inertia::flash(
        "toast",
        if is_done {
            "Your booking is cancelled. You owe nothing."
        } else {
            "We have your request. The fee counts from today, however long our answer takes."
        },
    )?;

    Ok(redirect!(my_bookings::show))
}

pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    cancellation_requests::withdraw(None, booking.id).await?;
    inertia::flash("toast", "Request withdrawn. Your booking stays as it was.")?;

    Ok(redirect!(my_bookings::show))
}
