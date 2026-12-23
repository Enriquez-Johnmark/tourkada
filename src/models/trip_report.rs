use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Departure;
use crate::pictures;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TripReportKind {
    /// Somebody was hurt or in danger, or something broke.
    Incident,
    /// Something was lost or found.
    Item,
    Other,
}

/// A photo that only staff see, unlike those of the booking site.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportPhoto {
    pub name: String,
    pub width: i32,
}

impl ReportPhoto {
    pub fn files(&self) -> Vec<String> {
        pictures::files(&self.name, self.width)
    }
}

/// Something that happened on a trip, as its guide tells the office.
#[model]
pub struct TripReport {
    pub id: u64,
    pub departure_id: u64,
    pub kind: TripReportKind,
    #[serde(skip)]
    pub body: Encrypted<String>,
    #[serde(skip)]
    pub photo: Option<Json<ReportPhoto>>,
    pub author_name: String,
    /// When a Manager was done with it.
    pub resolved_at: Option<Timestamp>,
    pub resolved_by: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub departure: BelongsTo<Departure>,
}

#[factory(TripReport)]
pub struct TripReportFactory;

impl TripReportFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<TripReport> {
        create!(TripReport {
            departure: Departure::factory(),
            kind: TripReportKind::Item,
            body: "A blue cap was left on the boat.",
            author_name: "Fe Fieldstaff",
        })
    }
}
