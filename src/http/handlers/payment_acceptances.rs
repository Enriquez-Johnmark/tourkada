use laravel::prelude::*;

use crate::actions::payments;
use crate::http::handlers::payments::tell_seats;
use crate::models::{Payment, User};

pub async fn store(Authenticated(actor): Authenticated<User>, payment: Payment) -> laravel::Result<Redirect> {
    let has_seats = payments::accept(&actor, payment.id).await?;
    tell_seats("Payment accepted, and the guest hears about it.", has_seats)?;

    Ok(Redirect::back())
}
