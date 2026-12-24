use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Booking, Payment, PaymentAccount};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OnlineRefundStatus {
    /// The office wants it, and the provider doesn't know yet.
    Asked,
    /// We told the provider, once. From here we only ask what became of it.
    Sent,
    /// The provider gave the money back. It became a refund of the booking.
    Done,
    /// The guest didn't get it, or nobody knows. A person has to look.
    Failed,
}

/// Money on its way back to a guest through the provider that took it.
#[model]
pub struct OnlineRefund {
    pub id: u64,
    pub payment_account_id: u64,
    pub booking_id: u64,
    pub payment_id: u64,
    /// Ours, and the provider keeps it with the refund.
    pub reference: String,
    pub provider_reference: Option<String>,
    pub amount_centavos: i64,
    pub status: OnlineRefundStatus,
    pub problem: Option<String>,
    pub asked_by: String,
    pub sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub payment_account: BelongsTo<PaymentAccount>,
    #[belongs_to]
    pub payment: BelongsTo<Payment>,
    #[belongs_to]
    pub booking: BelongsTo<Booking>,
}

impl OnlineRefund {
    pub fn is_open(&self) -> bool {
        matches!(self.status, OnlineRefundStatus::Asked | OnlineRefundStatus::Sent)
    }
}

#[factory(OnlineRefund)]
pub struct OnlineRefundFactory;

impl OnlineRefundFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<OnlineRefund> {
        create!(OnlineRefund {
            payment_account: PaymentAccount::factory().retired(),
            booking: Booking::factory(),
            payment: Payment::factory().accepted(),
            reference: format!("RF-{}", faker.unique().number(1..=99_999)),
            amount_centavos: 50_000,
            status: OnlineRefundStatus::Done,
            asked_by: "Marco Manager",
        })
    }
}
