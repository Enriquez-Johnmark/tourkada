use laravel::crypt::Encrypted;
use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Booking, Extra};

/// What a guest's seat is worth now. Only `Confirmed` and `Held` take a seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SeatState {
    Confirmed,
    Held,
    /// The hold ran out before anyone confirmed.
    Expired,
    Cancelled,
}

/// What the guide marked when the trip left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    Arrived,
    NoShow,
}

/// A day of birth, as its own type because only text, lists and our own types can be encrypted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Json)]
#[serde(transparent)]
pub struct BirthDate(pub Date);

/// A person who travels. A booking made on the phone may have guests whose names come later.
#[model]
pub struct Guest {
    pub id: u64,
    pub booking_id: u64,
    #[default]
    pub is_lead: bool,
    pub first_name: Option<String>,
    /// A guest with one name has it here.
    pub last_name: Option<String>,
    /// Encrypted, like the address, so nobody can search for it.
    #[serde(skip)]
    pub birthday: Option<Encrypted<BirthDate>>,
    #[serde(skip)]
    pub address: Option<Encrypted<String>>,
    /// A two-letter country code, such as PH.
    pub nationality: Option<String>,
    pub email: Option<String>,
    pub contact_number: Option<String>,
    pub whatsapp_number: Option<String>,
    pub rate_name: Option<String>,
    pub price_centavos: i64,
    /// What they added, at the price of the day they did. Discounts leave these alone.
    #[default]
    pub extras: Json<Vec<Extra>>,
    pub held_until: Option<Timestamp>,
    pub confirmed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub cancellation_reason: Option<String>,
    pub cancellation_asked_on: Option<Date>,
    pub cancellation_fee_centavos: Option<i64>,
    /// Where they sleep on a trip with a night.
    pub room_id: Option<u64>,
    pub arrived_at: Option<Timestamp>,
    pub no_show_at: Option<Timestamp>,
    /// When someone last marked them or took the mark away.
    pub marked_at: Option<Timestamp>,
    /// Why the no-show costs the guest nothing.
    pub no_show_override_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
}

impl Guest {
    /// Needs nothing else. `Booking::price_of` adds the rest.
    pub fn extras_centavos(&self) -> i64 {
        self.extras.iter().map(|extra| extra.price_centavos).sum()
    }

    pub fn name(&self) -> Option<String> {
        let names: Vec<&str> = [&self.first_name, &self.last_name]
            .into_iter()
            .filter_map(|name| name.as_deref())
            .collect();

        (!names.is_empty()).then(|| names.join(" "))
    }

    pub fn state_at(&self, now: Timestamp) -> SeatState {
        if self.cancelled_at.is_some() {
            SeatState::Cancelled
        } else if self.confirmed_at.is_some() {
            SeatState::Confirmed
        } else if self.held_until.is_some_and(|until| until > now) {
            SeatState::Held
        } else {
            SeatState::Expired
        }
    }

    pub fn mark(&self) -> Option<Mark> {
        if self.arrived_at.is_some() {
            Some(Mark::Arrived)
        } else if self.no_show_at.is_some() {
            Some(Mark::NoShow)
        } else {
            None
        }
    }

    /// The query for guests `state_at` would call `state`.
    pub fn in_state(state: SeatState, now: Timestamp) -> Condition {
        let waiting = Self::cancelled_at.is_null() & Self::confirmed_at.is_null();

        match state {
            SeatState::Confirmed => Self::cancelled_at.is_null() & Self::confirmed_at.is_not_null(),
            SeatState::Held => waiting & Self::held_until.gt(now),
            SeatState::Expired => waiting & Self::held_until.le(now),
            SeatState::Cancelled => Self::cancelled_at.is_not_null(),
        }
    }
}

#[factory(Guest)]
pub struct GuestFactory;

impl GuestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Guest> {
        create!(Guest {
            booking: Booking::factory(),
            first_name: fake.first_name(),
            last_name: fake.last_name(),
            price_centavos: 250_000,
            held_until: laravel::now() + 24.hours(),
        })
    }

    pub fn lead(self) -> Self {
        self.state(|guest, _| guest.is_lead(true).contact_number("+63 917 555 0101"))
    }

    pub fn confirmed(self) -> Self {
        self.state(|guest, _| guest.confirmed_at(laravel::now()))
    }

    pub fn expired(self) -> Self {
        self.state(|guest, _| guest.held_until(laravel::now() - 1.minute()))
    }

    pub fn cancelled(self) -> Self {
        self.state(|guest, _| {
            guest
                .cancelled_at(laravel::now())
                .cancellation_reason("Change of plans")
        })
    }
}
