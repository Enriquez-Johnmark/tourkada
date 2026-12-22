use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

use crate::models::TourPackage;

/// A repeating pattern that creates departures, such as every Monday and Friday until June.
#[model]
pub struct DepartureSchedule {
    pub id: u64,
    pub tour_package_id: u64,
    /// From 1 for Monday to 7 for Sunday.
    pub weekdays: Json<Vec<i8>>,
    pub starts_on: Date,
    pub ends_on: Date,
    pub departure_time: String,
    pub min_pax: i32,
    pub capacity: i32,
    /// How many days before the trip its decision date falls.
    pub decision_days: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
}

impl DepartureSchedule {
    pub fn runs_on(&self, day: Date) -> bool {
        self.starts_on <= day && day <= self.ends_on && self.weekdays.contains(&day.weekday().to_monday_one_offset())
    }

    pub fn decision_on(&self, departs_on: Date) -> Date {
        departs_on - self.decision_days.days()
    }
}

#[factory(DepartureSchedule)]
pub struct DepartureScheduleFactory;

impl DepartureScheduleFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<DepartureSchedule> {
        let today = laravel::now().date();

        create!(DepartureSchedule {
            tour_package: TourPackage::factory().published(),
            weekdays: vec![1, 3, 5],
            starts_on: today + 1.day(),
            ends_on: today + 28.days(),
            departure_time: "08:00",
            min_pax: 4,
            capacity: 12,
            decision_days: 7,
        })
    }
}
