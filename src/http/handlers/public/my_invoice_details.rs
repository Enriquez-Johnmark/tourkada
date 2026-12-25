use laravel::inertia;
use laravel::prelude::*;

use crate::actions::invoices;
use crate::http::handlers::invoice_details::BuyerFields;
use crate::http::handlers::public::my_bookings::{self, limit_requests, verified};

#[laravel::input]
#[validate(anyone)]
pub struct MyBuyerForm {
    #[validate(required)]
    buyer: BuyerFields,
}

/// The guest says whose name goes on the invoice, also after the trip.
pub async fn update(session: Session, Valid(form): Valid<MyBuyerForm>) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    limit_requests(&booking).await?;
    invoices::change_buyer(None, booking.id, Some(form.buyer.read())).await?;
    inertia::flash("toast", "Saved. We write the invoice in this name.")?;

    Ok(redirect!(my_bookings::show))
}

pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    invoices::change_buyer(None, booking.id, None).await?;
    inertia::flash("toast", "Removed. The invoice goes in the lead guest's name.")?;

    Ok(redirect!(my_bookings::show))
}
