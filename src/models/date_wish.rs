use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::TourPackage;

/// Someone who wants to hear when a trip without a date gets one. They are told once, and then forgotten.
#[model]
pub struct DateWish {
    pub id: u64,
    pub tour_package_id: u64,
    /// Always in lower case, so one address wishes for a trip once.
    pub email: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
}

#[factory(DateWish)]
pub struct DateWishFactory;

impl DateWishFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<DateWish> {
        create!(DateWish {
            tour_package: TourPackage::factory().published(),
            email: fake.unique().email().to_lowercase(),
        })
    }
}
