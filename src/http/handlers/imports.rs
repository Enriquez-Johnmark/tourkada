use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::imports::{self, DateOrder, Kind};
use crate::csv;
use crate::models::{PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct ImportForm {
    #[validate(required)]
    kind: Kind,
    #[validate(required)]
    dates: DateOrder,
    #[validate(required, max_kilobytes(1024))]
    file: UploadedFile,
}

pub async fn show() -> Page {
    let file = |kind: Kind| {
        let columns = kind.columns();
        // The titles and one line, to fill in...
        let example =
            csv::row(columns.iter().map(|column| column.name)) + &csv::row(columns.iter().map(|column| column.example));

        json!({ "kind": kind, "columns": columns, "example": csv::file(&example) })
    };

    inertia::render(
        "settings/Import",
        props! {
            "files" => [Kind::Packages, Kind::Departures, Kind::Bookings].map(file),
            "most_lines" => imports::MOST_LINES,
        },
    )
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<ImportForm>,
) -> laravel::Result<Redirect> {
    let count = imports::run(&actor, form.kind, form.dates, &form.file.bytes().await?).await?;
    let (one, many) = match form.kind {
        Kind::Packages => ("1 draft package", "draft packages"),
        Kind::Departures => ("1 draft departure", "draft departures"),
        Kind::Bookings => ("1 booking", "bookings"),
    };
    let saved = if count == 1 {
        one.to_owned()
    } else {
        format!("{count} {many}")
    };
    inertia::flash("toast", format!("Saved {saved}."))?;

    Ok(redirect!(show))
}
