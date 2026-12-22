use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Booking, Discount, DiscountKind, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DiscountRequestStatus {
    #[default]
    Pending,
    Approved,
    Refused,
}

/// A discount an agent asked for. It changes nothing until a Manager approves it.
#[model]
pub struct DiscountRequest {
    pub id: u64,
    pub booking_id: u64,
    pub agent_id: u64,
    pub discount: Json<Discount>,
    pub reason: String,
    #[default]
    pub status: DiscountRequestStatus,
    pub refusal_reason: Option<String>,
    pub decided_by: Option<u64>,
    pub decided_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to]
    pub agent: BelongsTo<User>,
}

#[factory(DiscountRequest)]
pub struct DiscountRequestFactory;

impl DiscountRequestFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<DiscountRequest> {
        create!(DiscountRequest {
            booking: Booking::factory(),
            agent: User::factory().agent(),
            discount: (Discount {
                kind: DiscountKind::Percent,
                amount: 5
            }),
            reason: "A returning customer",
        })
    }
}
