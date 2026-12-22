use laravel::http::{Next, middleware};
use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::public::my_bookings;

/// Details and changes need the code from the lead guest's email (BR-1). Handlers behind this read the booking with
/// `my_bookings::verified`.
#[middleware]
pub async fn require_verified_booking(session: Session, request: Request, next: Next) -> laravel::Result<Response> {
    if my_bookings::verified(&session).await?.is_none() {
        inertia::flash("toast", "Enter a new code to go on. The last one was for an hour.")?;

        return Ok(redirect!(my_bookings::show).into_response());
    }

    Ok(next.run(request).await)
}
