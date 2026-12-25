use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

use crate::models::Booking;
use crate::readable_code;

/// The number of an invoice that the company made in its own booklet or program. Tourkada makes none (D-156).
#[model]
pub struct Invoice {
    pub id: u64,
    pub booking_id: u64,
    pub number: String,
    #[serde(skip)]
    pub number_key: String,
    pub issued_on: Date,
    pub amount_centavos: i64,
    pub added_by: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
}

#[factory(Invoice)]
pub struct InvoiceFactory;

impl InvoiceFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Invoice> {
        let number = readable_code::generate(8);

        create!(Invoice {
            booking: Booking::factory(),
            number: number.as_str(),
            number_key: number.as_str(),
            issued_on: date(2026, 12, 1),
            amount_centavos: 250_000,
            added_by: "Marco Santos",
        })
    }
}
