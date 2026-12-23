use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions;
use crate::models::{CheckInPolicy, Departure, PortalPolicy, ReportPhoto, TripReport, TripReportKind, User};
use crate::pictures;

#[laravel::input]
#[validate(authorize(CheckInPolicy::open, route))]
pub struct TripReportForm {
    #[validate(required)]
    kind: TripReportKind,
    #[validate(required, max_length(5000), label = "what happened")]
    body: String,
    #[validate(mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    photo: Option<UploadedFile>,
}

/// What the guides of a trip tell the office. Field staff read it as long as they run the trip.
pub async fn index(Authenticated(user): Authenticated<User>, mut departure: Departure) -> laravel::Result<Page> {
    user.authorize(CheckInPolicy::open, &departure).await?;
    departure.load(Departure::tour_package).await?;
    let reports: Vec<Value> = actions::trip_reports::of(&departure)
        .await?
        .iter()
        .map(|report| {
            json!({
                "id": report.id,
                "kind": report.kind,
                "body": *report.body,
                "has_photo": report.photo.is_some(),
                "author_name": report.author_name,
                "created_at": report.created_at,
                "resolved_at": report.resolved_at,
                "resolved_by": report.resolved_by,
            })
        })
        .collect();

    Ok(inertia::render(
        "departures/Reports",
        props! {
            "reports" => reports,
            "is_open" => departure.has_started()?,
            "is_manager" => user.can(PortalPolicy::manage_packages, ()).await?,
            "trip" => json!({
                "id": departure.id,
                "title": departure.tour_package.title,
                "departs_on": departure.departs_on,
            }),
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<TripReportForm>,
) -> laravel::Result<Redirect> {
    let photo = match &form.photo {
        Some(file) => match pictures::store_photo(file).await? {
            Some(photo) => Some(ReportPhoto {
                name: photo.name,
                width: photo.width,
            }),
            None => invalid!(photo => pictures::UNREADABLE),
        },
        None => None,
    };
    actions::trip_reports::add(&actor, departure.id, form.kind, form.body, photo).await?;
    inertia::flash(
        "toast",
        match form.kind {
            TripReportKind::Incident => "Sent. The office gets an email about it now.",
            _ => "Sent to the office.",
        },
    )?;

    Ok(redirect!(index, &departure))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, report: TripReport) -> laravel::Result<Redirect> {
    actions::trip_reports::delete(&actor, report.id).await?;
    inertia::flash("toast", "Deleted.")?;

    Ok(Redirect::back())
}
