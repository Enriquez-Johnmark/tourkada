use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{TripReport, User};

pub async fn store(Authenticated(actor): Authenticated<User>, report: TripReport) -> laravel::Result<Redirect> {
    actions::trip_reports::resolve(&actor, report.id).await?;
    inertia::flash("toast", "Marked as dealt with.")?;

    Ok(Redirect::back())
}
