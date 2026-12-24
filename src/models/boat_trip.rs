use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Rate, TourPackage, Vehicle, boat_rates};

/// A package that a boat sails for one group, with what the whole boat costs.
#[model]
pub struct BoatTrip {
    pub id: u64,
    pub vehicle_id: u64,
    pub tour_package_id: u64,
    pub price_centavos: i64,
    /// How many guests the price covers.
    pub included_guests: i32,
    pub extra_guest_centavos: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
}

impl BoatTrip {
    pub fn rates(&self) -> Vec<Rate> {
        boat_rates(self.price_centavos, self.extra_guest_centavos)
    }
}

#[factory(BoatTrip)]
pub struct BoatTripFactory;

impl BoatTripFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<BoatTrip> {
        create!(BoatTrip {
            vehicle: Vehicle::factory().offered(),
            tour_package: TourPackage::factory().published(),
            price_centavos: 5_000_000,
            included_guests: 2,
            extra_guest_centavos: 500_000,
        })
    }
}
