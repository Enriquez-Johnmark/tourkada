use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde::{Deserialize, Serialize};

use crate::models::{Booking, TourPackage};

/// The only reasons to take a review off the site. A low rating isn't one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HiddenBecause {
    Offensive,
    /// It says who someone is, how to reach them or something else about their life.
    PrivateDetails,
    /// It isn't about the trip.
    OtherSubject,
    GuestAsked,
}

/// What a guest who travelled wrote about the trip. A booking has at most one.
#[model]
pub struct Review {
    pub id: u64,
    pub booking_id: u64,
    pub tour_package_id: u64,
    /// From 1 to 5.
    pub rating: i32,
    /// The name the guest wants on the site.
    pub author: String,
    pub body: Option<String>,
    pub travelled_on: Date,
    pub reply: Option<String>,
    pub replied_at: Option<Timestamp>,
    pub hidden_because: Option<HiddenBecause>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
}

impl Review {
    /// The reviews that visitors may read.
    pub fn is_shown() -> Condition {
        Self::hidden_because.is_null()
    }
}

#[factory(Review)]
pub struct ReviewFactory;

impl ReviewFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Review> {
        create!(Review {
            booking: Booking::factory(),
            tour_package: TourPackage::factory(),
            rating: 5,
            author: "Mika",
            body: "The hills were as green as in the photos.",
            travelled_on: date(2027, 1, 5),
        })
    }
}
