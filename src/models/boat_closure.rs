use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

use crate::models::Vehicle;

/// Days when nobody can book a boat, such as for repairs.
#[model]
pub struct BoatClosure {
    pub id: u64,
    pub vehicle_id: u64,
    pub starts_on: Date,
    pub ends_on: Date,
    /// Only for the office.
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
}

#[factory(BoatClosure)]
pub struct BoatClosureFactory;

impl BoatClosureFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<BoatClosure> {
        let today = laravel::now().date();

        create!(BoatClosure {
            vehicle: Vehicle::factory().offered(),
            starts_on: today + 7.days(),
            ends_on: today + 9.days(),
            reason: "New engine",
        })
    }
}
