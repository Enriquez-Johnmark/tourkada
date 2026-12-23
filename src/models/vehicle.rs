use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
}
