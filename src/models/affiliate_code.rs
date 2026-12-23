use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Booking, Discount, User};
use crate::readable_code;

/// Shows which agent sent a customer, which counts as a referral even without a discount. One without an agent is a
/// promo code of the company itself, and only gives a discount.
#[model]
pub struct AffiliateCode {
    pub id: u64,
    pub agent_id: Option<u64>,
    pub code: String,
    pub discount: Option<Json<Discount>>,
    /// The days when the discount applies. The code itself always works while it is active.
    pub starts_on: Option<Date>,
    pub ends_on: Option<Date>,
    /// How many bookings can get the discount. `discounts::of_code` counts them.
    pub max_bookings: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub agent: BelongsTo<Option<User>>,
    #[has_many]
    pub bookings: HasMany<Booking>,
}

impl AffiliateCode {
    pub fn discount_on(&self, day: Date) -> Option<Discount> {
        let runs = self.starts_on.is_none_or(|first| first <= day) && self.ends_on.is_none_or(|last| day <= last);

        self.discount.as_deref().copied().filter(|_| runs)
    }
}

#[factory(AffiliateCode)]
pub struct AffiliateCodeFactory;

impl AffiliateCodeFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<AffiliateCode> {
        create!(AffiliateCode {
            agent: User::factory().agent(),
            code: readable_code::generate(8),
        })
    }
}
