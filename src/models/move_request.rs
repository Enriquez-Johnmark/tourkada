use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Booking, Departure, DepartureStatus, Guest, Rate};
use crate::philippine_time;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MoveRequestStatus {
    #[default]
    Pending,
    Approved,
    Refused,
    /// The customer took it back, or the booking moved or ended in another way.
    Withdrawn,
}

/// A customer wants to go on another date. Nothing moves until a Manager approves.
#[model]
pub struct MoveRequest {
    pub id: u64,
    pub booking_id: u64,
    /// Where they want to go.
    pub departure_id: u64,
    /// The prices of that date on the day they asked.
    pub rates: Json<Vec<Rate>>,
    pub asked_on: Date,
    pub note: Option<String>,
    #[default]
    pub status: MoveRequestStatus,
    pub refusal_reason: Option<String>,
    pub decided_by: Option<u64>,
    pub decided_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to]
    pub departure: BelongsTo<Departure>,
}

impl MoveRequest {
    /// What this guest pays on the new date. A price that no longer exists stays as it was.
    pub fn price_of(rates: &[Rate], guest: &Guest) -> i64 {
        rates
            .iter()
            .find(|rate| rate.name == guest.rate_name)
            .map_or(guest.price_centavos, |rate| rate.price_centavos)
    }
}

#[factory(MoveRequest)]
pub struct MoveRequestFactory;

impl MoveRequestFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<MoveRequest> {
        create!(MoveRequest {
            booking: Booking::factory(),
            departure: Departure::factory().status(DepartureStatus::Scheduled),
            rates: Vec::<Rate>::new(),
            asked_on: philippine_time::today().expect("the Philippine time zone is known"),
        })
    }
}
