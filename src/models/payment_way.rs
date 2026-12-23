use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::ReportPhoto;

/// Where guests send their money themselves, such as the company's GCash number or bank account.
#[model]
pub struct PaymentWay {
    pub id: u64,
    pub name: String,
    pub account_name: Option<String>,
    pub account_number: Option<String>,
    pub instructions: Option<String>,
    /// A picture of the code that a banking app scans.
    pub code: Option<Json<ReportPhoto>>,
    /// Guests don't see it any more.
    pub retired_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(PaymentWay)]
pub struct PaymentWayFactory;

impl PaymentWayFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<PaymentWay> {
        create!(PaymentWay {
            name: format!("GCash {}", faker.unique().number(1..=99_999)),
            account_name: "Red Carabao Tours",
            account_number: "0917 555 0123",
        })
    }
}
