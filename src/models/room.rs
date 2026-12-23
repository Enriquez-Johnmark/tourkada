use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Departure;

/// A room that guests share on a trip with a night.
#[model]
pub struct Room {
    pub id: u64,
    pub departure_id: u64,
    pub name: String,
    /// How many guests it has beds for.
    pub sleeps: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub departure: BelongsTo<Departure>,
}

#[factory(Room)]
pub struct RoomFactory;

impl RoomFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<Room> {
        create!(Room {
            departure: Departure::factory(),
            name: format!("Room {}", faker.unique().number(1..=99_999)),
            sleeps: 2,
        })
    }
}
