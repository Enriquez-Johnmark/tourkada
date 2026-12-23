use laravel::prelude::*;
use laravel::storage;

use crate::models::{CheckInPolicy, TripReport, User};
use crate::pictures;

/// Only for people who may read the report. The page never tells the name of the file, because every other picture is
/// open to everyone who knows its name.
pub async fn show(Authenticated(user): Authenticated<User>, mut report: TripReport) -> laravel::Result<Response> {
    report.load(TripReport::departure).await?;
    user.authorize(CheckInPolicy::open, &*report.departure).await?;
    let file = report
        .photo
        .as_ref()
        .and_then(|photo| photo.files().pop())
        .or_abort(404)?;

    Ok(storage::response(&pictures::path(&file).await?)?
        .into_response()
        .with_header("cache-control", "private, no-store"))
}
