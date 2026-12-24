use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde::{Deserialize, Serialize};

use crate::models::{Booking, ReportPhoto};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentKind {
    Payment,
    /// Money that went back to the guest.
    Refund,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    /// The guest says they paid, and nobody checked it yet.
    Waiting,
    /// The company has the money. The database refuses to change it from here.
    Accepted,
    Refused,
}

/// Money for a booking, in or out. Only accepted ones count.
#[model]
pub struct Payment {
    pub id: u64,
    pub booking_id: u64,
    pub kind: PaymentKind,
    pub status: PaymentStatus,
    /// How it was paid, such as GCash. It keeps the name it had on that day.
    pub way: String,
    pub amount_centavos: i64,
    pub paid_on: Date,
    /// The number on the receipt.
    pub reference: Option<String>,
    #[serde(skip)]
    pub reference_key: Option<String>,
    /// Made by the phone that took this money at the meeting point.
    #[serde(skip)]
    pub phone_key: Option<String>,
    /// The company's account at the provider that took it.
    #[serde(skip)]
    pub payment_account_id: Option<u64>,
    /// The voucher that this came from, or went back to. Such money never came in or went out itself.
    #[serde(skip)]
    pub gift_voucher_id: Option<u64>,
    /// The guest's picture of the receipt. Only the office sees it.
    #[serde(skip)]
    pub proof: Option<Json<ReportPhoto>>,
    /// Who wrote it down. Nobody means the customer.
    pub added_by: Option<String>,
    pub checked_by: Option<String>,
    pub checked_at: Option<Timestamp>,
    pub refusal_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
}

#[factory(Payment)]
pub struct PaymentFactory;

impl PaymentFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Payment> {
        create!(Payment {
            booking: Booking::factory(),
            kind: PaymentKind::Payment,
            status: PaymentStatus::Waiting,
            way: "GCash",
            amount_centavos: 100_000,
            paid_on: date(2026, 12, 1),
        })
    }

    pub fn accepted(self) -> Self {
        self.state(|payment, _| payment.status(PaymentStatus::Accepted))
    }
}
