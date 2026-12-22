use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Departure, DepartureStatus, Guest, SeatState, TourPackage};

/// Letters and digits that are hard to confuse, so no 0, O, 1, I or L.
const REFERENCE_LETTERS: &str = "23456789ABCDEFGHJKMNPQRSTUVWXYZ";
const REFERENCE_LENGTH: usize = 8;

/// Where a booking came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BookingSource {
    WalkIn,
    Phone,
    SocialMedia,
    Email,
    Website,
    Agent,
}

/// A price per guest. The standard one has no name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rate {
    pub name: Option<String>,
    pub price_centavos: i64,
}

/// One or more guests on one departure. Each guest holds a seat of their own, and the booking's status follows theirs.
#[model]
pub struct Booking {
    pub id: u64,
    pub departure_id: u64,
    pub reference: String,
    pub source: BookingSource,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_number: Option<String>,
    /// The prices, terms and policy it was sold with.
    pub rates: Json<Vec<Rate>>,
    pub booking_terms: Option<String>,
    pub cancellation_policy: Option<String>,
    /// Why a Manager went over the departure's capacity.
    pub over_capacity_reason: Option<String>,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub departure: BelongsTo<Departure>,
    #[has_many]
    pub guests: HasMany<Guest>,
}

impl Booking {
    /// A reference nobody can work out from another one.
    pub fn new_reference() -> String {
        let mut reference = String::new();

        while reference.len() < REFERENCE_LENGTH {
            reference.extend(
                laravel::str::random(REFERENCE_LENGTH * 2)
                    .chars()
                    .filter(|letter| REFERENCE_LETTERS.contains(*letter))
                    .take(REFERENCE_LENGTH - reference.len()),
            );
        }

        reference
    }

    /// Its best seat decides: one confirmed guest makes a confirmed booking. Needs the guests.
    pub fn state(&self) -> SeatState {
        let now = laravel::now().timestamp();
        let states: Vec<SeatState> = self.guests.iter().map(|guest| guest.state_at(now)).collect();

        [SeatState::Confirmed, SeatState::Held, SeatState::Expired]
            .into_iter()
            .find(|state| states.contains(state))
            .unwrap_or(SeatState::Cancelled)
    }

    /// The query that finds bookings `state` would call `wanted`.
    pub fn in_state(wanted: SeatState) -> Condition {
        let now = laravel::now().timestamp();
        let has = |state| Self::guests.exists_where(Guest::in_state(state, now));

        match wanted {
            SeatState::Confirmed => has(SeatState::Confirmed),
            SeatState::Held => has(SeatState::Held) & !has(SeatState::Confirmed),
            SeatState::Expired => has(SeatState::Expired) & !has(SeatState::Held) & !has(SeatState::Confirmed),
            SeatState::Cancelled => !has(SeatState::Expired) & !has(SeatState::Held) & !has(SeatState::Confirmed),
        }
    }

    /// Bookings that still have a guest, even if their hold ran out.
    pub fn with_guests_left() -> Condition {
        Self::guests.exists_where(Guest::cancelled_at.is_null())
    }
}

/// A package's prices, with the standard one first.
pub fn rates_of(package: &TourPackage) -> Vec<Rate> {
    let standard = Rate {
        name: None,
        price_centavos: package.base_price_centavos,
    };
    let extra = package.extra_rates.iter().map(|rate| Rate {
        name: Some(rate.name.clone()),
        price_centavos: rate.price_centavos,
    });

    [standard].into_iter().chain(extra).collect()
}

/// Creates a booking without guests. Add them with `Guest::factory()`.
#[factory(Booking)]
pub struct BookingFactory;

impl BookingFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Booking> {
        create!(Booking {
            departure: Departure::factory().status(DepartureStatus::Scheduled),
            reference: Booking::new_reference(),
            source: BookingSource::Phone,
            rates: vec![Rate {
                name: None,
                price_centavos: 250_000,
            }],
        })
    }
}
