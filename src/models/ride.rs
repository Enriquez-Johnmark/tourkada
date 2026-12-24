use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{TourPackage, Vehicle, VehicleKind};

/// What a drive for one group needs, next to the package that holds its price and terms.
#[model]
pub struct Ride {
    pub id: u64,
    pub tour_package_id: u64,
    /// Where it starts, such as an airport or a town. The booking has the exact address.
    pub starts_from: String,
    /// Nothing when the van and its driver stay with the guests for some hours.
    pub goes_to: Option<String>,
    /// How long the guests are in the van, or have it.
    pub minutes: i32,
    /// How long the van needs to reach the pick-up.
    #[default]
    pub minutes_before: i32,
    /// How long until it is back and the driver has rested.
    #[default]
    pub minutes_after: i32,
    /// The first and the last time of a day that guests can choose.
    pub first_pickup: String,
    pub last_pickup: String,
    /// What it costs to keep the van waiting, in the company's own words.
    pub waiting: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
    /// Those that can do it.
    #[belongs_to_many]
    pub vehicles: BelongsToMany<Vehicle>,
}

impl Ride {
    /// What it is called everywhere.
    pub fn title(starts_from: &str, goes_to: Option<&str>, minutes: i32) -> String {
        match goes_to {
            Some(goes_to) => format!("{starts_from} to {goes_to}"),
            None => format!("{starts_from}: van and driver for {}", in_words(minutes)),
        }
    }

    /// The vans that can do it now, the smallest first. Needs the vans.
    pub fn vans(&self) -> Vec<&Vehicle> {
        let mut vans: Vec<&Vehicle> = self
            .vehicles
            .iter()
            .filter(|van| van.kind == VehicleKind::Road && van.retired_at.is_none())
            .collect();
        vans.sort_by_key(|van| (van.seats, van.id));

        vans
    }

    /// How many guests its largest van takes. Needs the vans.
    pub fn most_guests(&self) -> Option<i32> {
        self.vans().last().map(|van| van.seats)
    }
}

/// Such as "2 hours 30 minutes".
fn in_words(minutes: i32) -> String {
    let some = |count: i32, unit: &str| match count {
        0 => None,
        1 => Some(format!("1 {unit}")),
        _ => Some(format!("{count} {unit}s")),
    };

    [some(minutes / 60, "hour"), some(minutes % 60, "minute")]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
}

#[factory(Ride)]
pub struct RideFactory;

impl RideFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Ride> {
        create!(Ride {
            tour_package: TourPackage::factory().ride(),
            starts_from: "Puerto Princesa Airport",
            goes_to: "El Nido",
            minutes: 300,
            minutes_before: 0,
            minutes_after: 360,
            first_pickup: "06:00",
            last_pickup: "20:00",
            waiting: "₱500 for each hour",
        })
    }
}
