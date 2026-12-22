use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Booking, Guest, User};
use crate::philippine_time;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CancellationRequestStatus {
    #[default]
    Pending,
    Accepted,
    Dismissed,
    Withdrawn,
}

/// Someone wants to cancel a confirmed booking or some of its guests. The seats stay taken until a Manager decides.
#[model]
pub struct CancellationRequest {
    pub id: u64,
    pub booking_id: u64,
    /// Null for the whole booking.
    pub guest_ids: Option<Json<Vec<u64>>>,
    pub requested_by: Option<u64>,
    /// The fee counts from this day, however long the answer takes.
    pub asked_on: Date,
    pub reason: String,
    #[default]
    pub status: CancellationRequestStatus,
    pub dismissal_reason: Option<String>,
    pub decided_by: Option<u64>,
    pub decided_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to(foreign_key = "requested_by")]
    pub requester: BelongsTo<Option<User>>,
}

impl CancellationRequest {
    /// The guests it would still cancel.
    pub fn leaving<'a>(&self, guests: &'a [Guest]) -> Vec<&'a Guest> {
        guests
            .iter()
            .filter(|guest| guest.cancelled_at.is_none())
            .filter(|guest| self.guest_ids.as_ref().is_none_or(|ids| ids.contains(&guest.id)))
            .collect()
    }
}

#[factory(CancellationRequest)]
pub struct CancellationRequestFactory;

impl CancellationRequestFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<CancellationRequest> {
        create!(CancellationRequest {
            booking: Booking::factory(),
            asked_on: philippine_time::today().expect("the Philippine time zone is known"),
            reason: "Change of plans",
        })
    }
}
