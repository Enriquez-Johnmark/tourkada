use laravel::inertia;
use laravel::prelude::*;

use crate::actions::booking_codes;
use crate::http::handlers::public::my_bookings;

#[laravel::input]
#[validate(anyone)]
pub struct CodeForm {
    #[validate(required, max_length(20))]
    code: String,
}

/// Email a code to the lead guest of the booking this browser found.
pub async fn store(session: Session) -> laravel::Result<Redirect> {
    let Some(booking) = my_bookings::opened(&session).await? else {
        return Ok(redirect!(my_bookings::show));
    };
    booking_codes::send(&booking).await?;
    inertia::flash("code_sent", true)?;

    Ok(redirect!(my_bookings::show))
}

pub async fn update(session: Session, Valid(form): Valid<CodeForm>) -> laravel::Result<Redirect> {
    let Some(booking) = my_bookings::opened(&session).await? else {
        return Ok(redirect!(my_bookings::show));
    };
    let email = booking_codes::redeem(&booking, &form.code).await?;
    my_bookings::verify(&session, booking.id, email)?;

    Ok(redirect!(my_bookings::show))
}
