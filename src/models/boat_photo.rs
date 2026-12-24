use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Vehicle;
use crate::pictures;

#[model]
pub struct BoatPhoto {
    pub id: u64,
    pub vehicle_id: u64,
    /// The start of its file names. See `pictures::files`.
    pub name: String,
    pub width: i32,
    pub height: i32,
    /// What the photo shows, for people who can't see it.
    pub description: String,
    /// The first is the boat's main photo.
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
}

impl BoatPhoto {
    pub fn files(&self) -> Vec<String> {
        pictures::files(&self.name, self.width)
    }
}

#[factory(BoatPhoto)]
pub struct BoatPhotoFactory;

impl BoatPhotoFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<BoatPhoto> {
        create!(BoatPhoto {
            vehicle: Vehicle::factory().offered(),
            name: laravel::str::random(40),
            width: 1200,
            height: 800,
            description: "The boat at anchor in a lagoon",
            position: 0,
        })
    }
}
