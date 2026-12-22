use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DiscountKind {
    Percent,
    Fixed,
}

/// What comes off the price of each guest: a percentage, or an amount in centavos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discount {
    pub kind: DiscountKind,
    pub amount: i64,
}

impl Discount {
    /// A centavo that can't be split stays in the price.
    pub fn off(self, price_centavos: i64) -> i64 {
        match self.kind {
            DiscountKind::Percent => price_centavos * self.amount / 100,
            DiscountKind::Fixed => self.amount.min(price_centavos),
        }
    }
}
