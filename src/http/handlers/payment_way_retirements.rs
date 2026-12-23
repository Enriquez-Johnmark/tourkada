use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payment_ways;
use crate::models::{PaymentWay, User};

pub async fn store(Authenticated(actor): Authenticated<User>, way: PaymentWay) -> laravel::Result<Redirect> {
    payment_ways::retire(&actor, way.id, Some(laravel::now().timestamp())).await?;
    inertia::flash("toast", format!("Guests don't see {} any more.", way.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, way: PaymentWay) -> laravel::Result<Redirect> {
    payment_ways::retire(&actor, way.id, None).await?;
    inertia::flash("toast", format!("Guests see {} again.", way.name))?;

    Ok(Redirect::back())
}
