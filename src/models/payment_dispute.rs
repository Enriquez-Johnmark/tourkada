use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{OnlinePayment, PaymentAccount};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DisputeStatus {
    /// The company has to answer at the provider, or it loses the money.
    NeedsAnswer,
    /// The bank decides.
    UnderReview,
    /// The company keeps the money.
    Won,
    /// The guest has the money back.
    Lost,
}

/// A guest asked their bank to take back a payment. Everything here is what the provider says about it.
#[model]
pub struct PaymentDispute {
    pub id: u64,
    pub payment_account_id: u64,
    pub online_payment_id: u64,
    /// The provider's number for the dispute.
    pub reference: String,
    pub amount_centavos: i64,
    pub reason: Option<String>,
    pub status: DisputeStatus,
    pub opened_at: Timestamp,
    pub answer_by: Option<Timestamp>,
    /// When the office heard that the last day is near.
    #[serde(skip)]
    pub warned_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub payment_account: BelongsTo<PaymentAccount>,
    #[belongs_to]
    pub online_payment: BelongsTo<OnlinePayment>,
}

#[factory(PaymentDispute)]
pub struct PaymentDisputeFactory;

impl PaymentDisputeFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<PaymentDispute> {
        create!(PaymentDispute {
            payment_account: PaymentAccount::factory(),
            online_payment: OnlinePayment::factory(),
            reference: format!("dp_{}", faker.unique().number(1..=99_999)),
            amount_centavos: 100_000,
            reason: "Unrecognized transaction",
            status: DisputeStatus::NeedsAnswer,
            opened_at: laravel::now(),
            answer_by: laravel::now().timestamp() + 120.hours(),
        })
    }
}
