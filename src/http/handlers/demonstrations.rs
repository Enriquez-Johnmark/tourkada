use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::demonstrations::KEPT_DAYS;
use crate::models::DemonstrationRequest;

pub async fn index() -> laravel::Result<Page> {
    let requests = DemonstrationRequest::query()
        .order_by(DemonstrationRequest::id.desc())
        .paginate(20)
        .await?;

    Ok(inertia::render(
        "companies/Demonstrations",
        props! { "requests" => requests, "kept_days" => KEPT_DAYS },
    ))
}

pub async fn destroy(request: DemonstrationRequest) -> laravel::Result<Redirect> {
    request.delete().await?;
    inertia::flash("toast", "The request is deleted.")?;

    Ok(Redirect::back())
}
