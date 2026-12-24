use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde::{Deserialize, Serialize};

use crate::models::ReportPhoto;
use crate::readable_code;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GiftVoucherStatus {
    /// Ordered on the site. Its code stays a secret until it is paid.
    Unpaid,
    /// The buyer says they paid, and nobody checked it yet.
    Waiting,
    /// The company has the money, so the code pays for trips.
    Active,
    /// The buyer got the money back.
    Returned,
}

/// Money for the company's trips that someone paid ahead. The database refuses to take more from it than it holds.
#[model]
pub struct GiftVoucher {
    pub id: u64,
    /// What names it, such as GV-ABCD2345. It pays for nothing.
    pub reference: String,
    /// What pays. Never put it in a log, an address or the audit log.
    #[serde(skip)]
    pub code: String,
    pub status: GiftVoucherStatus,
    pub amount_centavos: i64,
    #[default]
    pub used_centavos: i64,
    pub for_name: Option<String>,
    /// What the buyer wrote for them.
    pub message: Option<String>,
    pub buyer_name: Option<String>,
    pub buyer_email: Option<String>,
    /// How it was paid, such as GCash.
    pub way: Option<String>,
    pub paid_on: Option<Date>,
    /// The number on the receipt.
    pub payment_number: Option<String>,
    #[serde(skip)]
    pub reference_key: Option<String>,
    /// The buyer's picture of the receipt. Only the office sees it.
    #[serde(skip)]
    pub proof: Option<Json<ReportPhoto>>,
    /// Who sold it. Nobody means the buyer ordered it on the site.
    pub added_by: Option<String>,
    pub checked_by: Option<String>,
    pub checked_at: Option<Timestamp>,
    pub refusal_reason: Option<String>,
    pub returned_way: Option<String>,
    pub returned_on: Option<Date>,
    pub returned_by: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl GiftVoucher {
    pub fn left_centavos(&self) -> i64 {
        self.amount_centavos - self.used_centavos
    }

    pub fn is_paid(&self) -> bool {
        matches!(self.status, GiftVoucherStatus::Active | GiftVoucherStatus::Returned)
    }

    /// The code as people read it, such as ABCD-EFGH-JKLM.
    pub fn written_code(&self) -> String {
        let letters: Vec<char> = self.code.chars().collect();

        letters
            .chunks(4)
            .map(|part| part.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("-")
    }
}

#[factory(GiftVoucher)]
pub struct GiftVoucherFactory;

impl GiftVoucherFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<GiftVoucher> {
        create!(GiftVoucher {
            reference: format!("GV-{}", readable_code::generate(8)),
            code: readable_code::generate(12),
            status: GiftVoucherStatus::Active,
            amount_centavos: 500_000,
            for_name: "Ana",
            buyer_name: "Ben Reyes",
            buyer_email: "ben@example.com",
            way: "GCash",
            paid_on: date(2026, 12, 1),
        })
    }

    pub fn unpaid(self) -> Self {
        self.state(|voucher, _| {
            voucher
                .status(GiftVoucherStatus::Unpaid)
                .way(None::<String>)
                .paid_on(None::<Date>)
        })
    }
}
