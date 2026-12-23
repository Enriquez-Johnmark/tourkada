use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Departure;

/// Someone who wants to hear when a full departure has seats again. It holds no seat.
#[model]
pub struct WaitingListEntry {
    pub id: u64,
    pub departure_id: u64,
    /// Always in lower case, so one address is on a list once.
    pub email: String,
    pub guests: i32,
    pub asked_at: Timestamp,
    /// Set once we wrote to them. They are told once, unless they ask again.
    pub told_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub departure: BelongsTo<Departure>,
}

#[factory(WaitingListEntry)]
pub struct WaitingListEntryFactory;

impl WaitingListEntryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WaitingListEntry> {
        create!(WaitingListEntry {
            departure: Departure::factory(),
            email: fake.unique().email().to_lowercase(),
            guests: 2,
            asked_at: laravel::now(),
        })
    }
}
