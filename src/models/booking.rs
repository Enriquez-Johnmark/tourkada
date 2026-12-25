use laravel::crypt::Encrypted;
use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{
    AffiliateCode, CancellationRequest, Departure, DepartureStatus, Discount, DiscountRequest, FeeStep, Guest, Invoice,
    MoveRequest, Payment, SeatState, TourPackage, User, cancellation_fee,
};
use crate::readable_code;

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
    /// Made before the company came to Tourkada.
    Imported,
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
    /// The company's own number for a booking it made before Tourkada.
    #[serde(skip)]
    pub old_reference: Option<String>,
    #[serde(skip)]
    pub emergency_contact_name: Option<Encrypted<String>>,
    #[serde(skip)]
    pub emergency_contact_number: Option<Encrypted<String>>,
    /// What the guests want the company to know, such as food, health or their hotel.
    #[serde(skip)]
    pub guest_request: Option<Encrypted<String>>,
    /// One of the package's pick-up places. Nothing means that they come to the meeting point.
    pub pickup_place: Option<String>,
    /// Where a ride picks its guests up and drops them off, and the flight they come with. Whoever drives sees them.
    #[serde(skip)]
    pub pickup_address: Option<Encrypted<String>>,
    #[serde(skip)]
    pub dropoff_address: Option<Encrypted<String>>,
    #[serde(skip)]
    pub flight_number: Option<Encrypted<String>>,
    /// What only Managers read.
    #[serde(skip)]
    pub office_note: Option<Encrypted<String>>,
    /// Whose name the guests want on the invoice. Without it, the invoice is for the lead guest.
    #[serde(skip)]
    pub invoice_name: Option<Encrypted<String>>,
    #[serde(skip)]
    pub invoice_address: Option<Encrypted<String>>,
    #[serde(skip)]
    pub invoice_tax_number: Option<Encrypted<String>>,
    #[serde(skip)]
    pub invoice_asked_at: Option<Timestamp>,
    /// Why this booking gets no invoice of its own.
    #[serde(skip)]
    pub no_invoice_reason: Option<String>,
    /// The prices, terms, policy and fees it was sold with.
    pub rates: Json<Vec<Rate>>,
    pub booking_terms: Option<String>,
    pub cancellation_policy: Option<String>,
    pub cancellation_fees: Json<Vec<FeeStep>>,
    /// The least that a cancelled guest pays.
    pub non_refundable_centavos: i64,
    /// What secures the seats: a part of the total, or an amount for each guest. Neither was asked for before
    /// payments came to Tourkada.
    pub downpayment_percent: Option<i32>,
    pub downpayment_centavos: Option<i64>,
    /// Days before the trip when everything has to be paid.
    #[default]
    pub balance_due_days: i32,
    /// When the customer accepted the terms on the company's site.
    pub terms_accepted_at: Option<Timestamp>,
    /// Days before the trip when the customer asked to move it, if they did. The fewest, if they moved twice.
    pub days_left_when_moved: Option<i32>,
    /// Why a Manager went over the departure's capacity.
    pub over_capacity_reason: Option<String>,
    /// Why a Manager lets the guests join before everything is paid.
    #[serde(skip)]
    pub balance_exception_reason: Option<String>,
    pub created_by: Option<u64>,
    /// The agent who brought it.
    pub agent_id: Option<u64>,
    pub affiliate_code_id: Option<u64>,
    /// What the code gave on the day it was used.
    pub code_discount: Option<Json<Discount>>,
    /// What a Manager approved for the agent.
    pub approved_discount: Option<Json<Discount>>,
    /// What the agent earned. Null until the trip has run.
    pub agent_points: Option<i64>,
    /// When everyone's details were deleted. What stays is the money, the dates and the reference.
    pub guest_details_deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub departure: BelongsTo<Departure>,
    #[belongs_to]
    pub agent: BelongsTo<Option<User>>,
    #[belongs_to]
    pub affiliate_code: BelongsTo<Option<AffiliateCode>>,
    #[has_many]
    pub guests: HasMany<Guest>,
    #[has_many]
    pub discount_requests: HasMany<DiscountRequest>,
    #[has_many]
    pub cancellation_requests: HasMany<CancellationRequest>,
    #[has_many]
    pub move_requests: HasMany<MoveRequest>,
    #[has_many]
    pub payments: HasMany<Payment>,
    #[has_many]
    pub invoices: HasMany<Invoice>,
}

impl Booking {
    /// A reference nobody can work out from another one.
    pub fn new_reference() -> String {
        readable_code::generate(REFERENCE_LENGTH)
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

    /// Whether the company said yes to at least one guest who is still coming. Needs the guests.
    pub fn has_confirmed_guest(&self) -> bool {
        self.state() == SeatState::Confirmed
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

    /// What comes off a guest's price. Only the larger of two discounts applies.
    pub fn discount_on(&self, price_centavos: i64) -> i64 {
        [&self.code_discount, &self.approved_discount]
            .into_iter()
            .flatten()
            .map(|discount| discount.off(price_centavos))
            .max()
            .unwrap_or(0)
    }

    /// What a guest pays: their price after the discount, and their extras.
    pub fn price_of(&self, guest: &Guest) -> i64 {
        guest.price_centavos - self.discount_on(guest.price_centavos) + guest.extras_centavos()
    }

    /// What the guests who are still coming pay. Needs the guests.
    pub fn total(&self) -> i64 {
        self.guests
            .iter()
            .filter(|guest| guest.cancelled_at.is_none())
            .map(|guest| self.price_of(guest))
            .sum()
    }

    /// What has to be paid to secure the seats of everyone who is still coming, in whole pesos. Needs the guests.
    pub fn downpayment(&self) -> i64 {
        let total = self.total();

        if let Some(each) = self.downpayment_centavos {
            let coming = self.guests.iter().filter(|guest| guest.cancelled_at.is_none());

            return coming.map(|_| each).sum::<i64>().min(total);
        }

        let part = total * i64::from(self.downpayment_percent.unwrap_or(0));

        ((part + 9_999) / 10_000 * 100).min(total)
    }

    /// What this guest owes for cancelling on that day. A seat that was never confirmed costs nothing.
    pub fn fee_for(&self, guest: &Guest, departs_on: Date, asked_on: Date) -> laravel::Result<i64> {
        if guest.confirmed_at.is_none() {
            return Ok(0);
        }

        let days = asked_on.until(departs_on)?.get_days();
        // Moving to a later date never makes it cheaper to cancel (BR-2f)...
        let days = self.days_left_when_moved.map_or(days, |moved| days.min(moved));

        Ok(cancellation_fee(
            &self.cancellation_fees,
            self.non_refundable_centavos,
            self.price_of(guest),
            days,
        ))
    }

    /// What this guest owes the company in the end: the price, or the fee of someone who cancelled or never came.
    pub fn owed_by(&self, guest: &Guest, departs_on: Date) -> laravel::Result<i64> {
        if guest.cancelled_at.is_some() {
            return Ok(guest.cancellation_fee_centavos.unwrap_or(0));
        }

        // A no-show counts as cancelling on the day of the trip, unless a Manager decided otherwise (BR-15)...
        if guest.no_show_at.is_some() {
            // The boat or van left with the others, so its price stays, whoever of them carries it...
            if [Some(WHOLE_BOAT), Some(WHOLE_VAN)].contains(&guest.rate_name.as_deref())
                && self.guests.iter().any(|other| {
                    other.confirmed_at.is_some() && other.cancelled_at.is_none() && other.no_show_at.is_none()
                })
            {
                return Ok(self.price_of(guest));
            }

            return match guest.no_show_override_reason {
                Some(_) => Ok(0),
                None => self.fee_for(guest, departs_on, departs_on),
            };
        }

        Ok(guest.confirmed_at.map_or(0, |_| self.price_of(guest)))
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

/// The lead guest carries the price of the whole boat, so nobody owes it twice (D-139).
pub const WHOLE_BOAT: &str = "Whole boat";
pub const IN_BOAT_PRICE: &str = "Included in the boat";
pub const EXTRA_ON_BOAT: &str = "Extra guest";
pub const WHOLE_VAN: &str = "Whole van";
pub const IN_VAN_PRICE: &str = "Included in the van";

/// The prices of a group that has a boat to itself, for its first guest, those in the price, and those after them.
pub fn boat_rates(price_centavos: i64, extra_guest_centavos: i64) -> Vec<Rate> {
    named([
        (WHOLE_BOAT, price_centavos),
        (IN_BOAT_PRICE, 0),
        (EXTRA_ON_BOAT, extra_guest_centavos),
    ])
}

/// The same for a van, which costs as much for one guest as for all its seats.
pub fn van_rates(price_centavos: i64) -> Vec<Rate> {
    named([(WHOLE_VAN, price_centavos), (IN_VAN_PRICE, 0), (EXTRA_ON_BOAT, 0)])
}

fn named(rates: [(&str, i64); 3]) -> Vec<Rate> {
    rates
        .map(|(name, price_centavos)| Rate {
            name: Some(name.to_owned()),
            price_centavos,
        })
        .to_vec()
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
            cancellation_fees: vec![FeeStep {
                days_before: 0,
                percent: 100,
            }],
            non_refundable_centavos: 0,
        })
    }
}
