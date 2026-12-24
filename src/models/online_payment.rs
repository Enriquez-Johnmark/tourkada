use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::PaymentAccount;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OnlinePaymentStatus {
    /// The provider's page is open, and nobody paid on it yet.
    Open,
    /// The provider said that the money is there. It became a payment of the booking.
    Paid,
    Closed,
}

/// One visit to the provider's page. Only the provider's own answer turns it into a payment.
#[model]
pub struct OnlinePayment {
    pub id: u64,
    pub payment_account_id: u64,
    /// What it pays for: a booking, a gift voucher, or nothing when an Admin tries the provider.
    pub booking_id: Option<u64>,
    pub gift_voucher_id: Option<u64>,
    /// Ours, and the provider keeps it with the payment.
    pub reference: String,
    pub provider_reference: String,
    #[serde(skip)]
    pub url: String,
    pub amount_centavos: i64,
    pub status: OnlinePaymentStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub payment_account: BelongsTo<PaymentAccount>,
}

#[factory(OnlinePayment)]
pub struct OnlinePaymentFactory;

impl OnlinePaymentFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<OnlinePayment> {
        create!(OnlinePayment {
            payment_account: PaymentAccount::factory(),
            reference: format!("TK-{}", faker.unique().number(1..=99_999)),
            provider_reference: "cs_1",
            url: "https://checkout.paymongo.com/cs_1",
            amount_centavos: 10_000,
            status: OnlinePaymentStatus::Open,
        })
    }
}
