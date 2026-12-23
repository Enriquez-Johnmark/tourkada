use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Booking, Guest};

/// The waiver that a guest signed. It keeps the words of that day, because the company's own can change later.
#[model]
pub struct Waiver {
    pub id: u64,
    pub booking_id: u64,
    pub guest_id: u64,
    /// The full name they typed. An adult signs for a child, so it can differ from the guest's.
    pub signed_by: Option<String>,
    pub body: String,
    pub signed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to]
    pub guest: BelongsTo<Guest>,
}

#[factory(Waiver)]
pub struct WaiverFactory;

impl WaiverFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Waiver> {
        create!(Waiver {
            booking: Booking::factory(),
            guest: Guest::factory(),
            signed_by: "Ana Reyes",
            body: "I know that the sea can be rough.",
            signed_at: laravel::now(),
        })
    }
}
