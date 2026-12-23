use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// Someone who asked for the company's news.
#[model]
pub struct Subscriber {
    pub id: u64,
    pub email: String,
    pub asked_at: Timestamp,
    /// When they said yes from their own inbox. Nobody gets news before that.
    pub confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One email for everyone who asked for news.
#[model]
pub struct Newsletter {
    pub id: u64,
    pub subject: String,
    /// Paragraphs with an empty line between them.
    pub body: String,
    /// The packages it shows, in this order.
    pub package_ids: Json<Vec<u64>>,
    pub sent_at: Option<Timestamp>,
    pub sent_by: Option<String>,
    /// How many people it went to.
    pub recipients: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Subscriber)]
pub struct SubscriberFactory;

impl SubscriberFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<Subscriber> {
        create!(Subscriber {
            email: faker.unique().email(),
            asked_at: laravel::now(),
            confirmed_at: laravel::now(),
        })
    }
}

#[factory(Newsletter)]
pub struct NewsletterFactory;

impl NewsletterFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Newsletter> {
        create!(Newsletter {
            subject: "New boats for summer",
            body: "Our new boats are here.\n\nCome and see them.",
            package_ids: Vec::new(),
        })
    }
}
