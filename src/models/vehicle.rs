use laravel::db::Json;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{BoatPhoto, BoatTrip, TourPackage, VideoLink};

/// Whether guests ride in it or sail on it. A trip often needs both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum VehicleKind {
    Road,
    Boat,
}

/// A van, bus, car or boat that carries guests.
#[model]
pub struct Vehicle {
    pub id: u64,
    pub name: String,
    pub kind: VehicleKind,
    /// Seats for guests, without the driver or the crew.
    pub seats: i32,
    /// Nobody can choose it any more. Earlier trips still name it.
    pub retired_at: Option<Timestamp>,
    /// One group can book the whole boat on the company's site.
    #[default]
    pub is_offered: bool,
    /// The last part of the address of its page. It never changes, because guests share the link.
    pub slug: Option<String>,
    pub description: Option<String>,
    /// How long the boat is, in the company's own words, such as 18 meters.
    pub length: Option<String>,
    pub cabins: Option<i32>,
    /// How many guests can sleep on board. Without it, the boat sails only trips of one day for a group.
    pub overnight_guests: Option<i32>,
    #[default]
    pub videos: Json<Vec<VideoLink>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub boat_trips: HasMany<BoatTrip>,
    #[has_many]
    pub boat_photos: HasMany<BoatPhoto>,
}

impl Vehicle {
    /// How many guests one group can bring on this trip.
    pub fn guests_on(&self, package: &TourPackage) -> Option<i32> {
        if package.itinerary.len() > 1 {
            self.overnight_guests
        } else {
            Some(self.seats)
        }
    }
}

#[factory(Vehicle)]
pub struct VehicleFactory;

impl VehicleFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<Vehicle> {
        create!(Vehicle {
            name: format!("Van {}", faker.unique().number(1..=99_999)),
            kind: VehicleKind::Road,
            seats: 14,
        })
    }

    /// A boat that a group can book for itself. It still needs trips.
    pub fn offered(self) -> Self {
        self.state(|vehicle, faker| {
            let number = faker.unique().number(1..=99_999);

            vehicle
                .name(format!("MB Amihan {number}"))
                .kind(VehicleKind::Boat)
                .seats(10)
                .overnight_guests(6)
                .is_offered(true)
                .slug(format!("mb-amihan-{number}"))
        })
    }
}
