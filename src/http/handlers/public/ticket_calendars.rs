use laravel::http::Download;
use laravel::prelude::*;

use crate::actions::tickets;
use crate::http::handlers::public::tickets::of_link;

pub async fn show(Params((_, id)): Params<(String, u64)>) -> laravel::Result<Download> {
    let booking = of_link(id).await?;
    laravel::abort_unless(tickets::is_valid(&booking)?, 404)?;

    Ok(Download::new(
        format!("trip-{}.ics", booking.reference.to_lowercase()),
        tickets::calendar(&booking).await?,
    ))
}
