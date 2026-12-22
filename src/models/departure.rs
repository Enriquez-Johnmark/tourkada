use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Booking, TourPackage, User};
use crate::philippine_time;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DepartureStatus {
    Draft,
    /// On sale, but the company hasn't promised that it will run.
    Scheduled,
    /// The company has decided that it will run.
    Confirmed,
    Completed,
    Cancelled,
    /// Its bookings went to another departure.
    Moved,
}

impl DepartureStatus {
    /// The only changes BR-6a allows.
    pub fn can_become(self, next: Self) -> bool {
        use DepartureStatus::*;

        matches!(
            (self, next),
            (Draft, Scheduled)
                | (Scheduled, Confirmed | Cancelled | Moved)
                | (Confirmed, Completed | Cancelled | Moved)
        )
    }

    /// Nothing about the departure can change any more.
    pub fn is_final(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Moved)
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Draft => "a draft",
            Self::Scheduled => "scheduled",
            Self::Confirmed => "confirmed",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Moved => "moved",
        }
    }
}

/// One package on one date. Two departures never share seats, even on the same date.
#[model]
pub struct Departure {
    pub id: u64,
    pub tour_package_id: u64,
    /// The schedule that created it, if one did.
    pub departure_schedule_id: Option<u64>,
    #[default]
    pub status: DepartureStatus,
    /// The date in the Philippines.
    pub departs_on: Date,
    pub departure_time: String,
    pub min_pax: i32,
    pub capacity: i32,
    /// The last day to decide whether a departure below its minimum runs.
    pub decision_on: Date,
    pub cancellation_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
    #[has_many]
    pub bookings: HasMany<Booking>,
    /// The people who run it.
    #[belongs_to_many]
    pub staff: BelongsToMany<User>,
}

impl Departure {
    pub fn takes_bookings(&self) -> laravel::Result<bool> {
        let is_on_sale = matches!(self.status, DepartureStatus::Scheduled | DepartureStatus::Confirmed);

        Ok(is_on_sale && !self.has_left()?)
    }

    /// The last moment guests can book. Needs the package.
    pub fn booking_cutoff(&self) -> laravel::Result<Timestamp> {
        let leaves = philippine_time::moment(self.departs_on, &self.departure_time)?;

        Ok(leaves - i64::from(self.tour_package.booking_cutoff_hours).hours())
    }

    /// The day the trip ends, one day for each day of its itinerary. Needs the package.
    pub fn last_day(&self) -> Date {
        let days = i64::try_from(self.tour_package.itinerary.len()).unwrap_or(1).max(1);

        self.departs_on + (days - 1).days()
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.departs_on <= other.last_day() && other.departs_on <= self.last_day()
    }

    pub fn has_left(&self) -> laravel::Result<bool> {
        Ok(philippine_time::moment(self.departs_on, &self.departure_time)? <= laravel::now().timestamp())
    }
}

#[factory(Departure)]
pub struct DepartureFactory;

impl DepartureFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Departure> {
        let departs_on = laravel::now().date() + 30.days();

        create!(Departure {
            tour_package: TourPackage::factory().published(),
            departs_on: departs_on,
            departure_time: "08:00",
            min_pax: 4,
            capacity: 12,
            decision_on: departs_on - 7.days(),
        })
    }

    pub fn status(self, status: DepartureStatus) -> Self {
        self.state(move |departure, _| {
            let departure = departure.status(status);

            if status == DepartureStatus::Cancelled {
                departure.cancellation_reason("Typhoon")
            } else {
                departure
            }
        })
    }
}
