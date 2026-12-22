use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Booking, Departure, DepartureStatus, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DateChangeStatus {
    #[default]
    Open,
    /// Every booking has an answer.
    Finished,
    Withdrawn,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    #[default]
    Waiting,
    /// Moved to the proposed date.
    Accepted,
    OtherDate,
    /// Cancelled with a full refund.
    Refund,
    /// The booking was cancelled before anyone answered.
    Cancelled,
    /// The original date came first, so it was cancelled with a full refund.
    NoAnswer,
    /// The company took the question back.
    Withdrawn,
}

impl Answer {
    pub fn moved(self) -> bool {
        matches!(self, Self::Accepted | Self::OtherDate)
    }
}

/// The company asks the bookings of a departure to move to another one, or to choose after it cancelled the trip.
#[model]
pub struct DateChange {
    pub id: u64,
    pub departure_id: u64,
    pub new_departure_id: Option<u64>,
    pub reason: String,
    pub answer_by: Timestamp,
    #[default]
    pub status: DateChangeStatus,
    pub overdue_alerted_at: Option<Timestamp>,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub departure: BelongsTo<Departure>,
    #[belongs_to(foreign_key = "new_departure_id")]
    pub new_departure: BelongsTo<Option<Departure>>,
    #[has_many]
    pub answers: HasMany<DateChangeAnswer>,
}

/// What one booking said, through its lead guest.
#[model]
pub struct DateChangeAnswer {
    pub id: u64,
    pub date_change_id: u64,
    pub booking_id: u64,
    #[default]
    pub answer: Answer,
    pub answered_at: Option<Timestamp>,
    pub answered_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub date_change: BelongsTo<DateChange>,
    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to(foreign_key = "answered_by")]
    pub staff_member: BelongsTo<Option<User>>,
}

/// Creates a question without answers. Add them with `DateChangeAnswer::factory()`.
#[factory(DateChange)]
pub struct DateChangeFactory;

impl DateChangeFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<DateChange> {
        create!(DateChange {
            departure: Departure::factory()
                .status(DepartureStatus::Scheduled)
                .state(|departure, _| departure.is_moving(true)),
            new_departure: Departure::factory().status(DepartureStatus::Scheduled),
            reason: "Rough seas",
            answer_by: laravel::now() + 72.hours(),
        })
    }

    /// The trip was called off, so no date is offered.
    pub fn cancelled_trip(self) -> Self {
        self.state(|change, _| change.new_departure_id(None::<u64>))
    }
}

#[factory(DateChangeAnswer)]
pub struct DateChangeAnswerFactory;

impl DateChangeAnswerFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<DateChangeAnswer> {
        create!(DateChangeAnswer {
            date_change: DateChange::factory(),
            booking: Booking::factory(),
        })
    }
}
