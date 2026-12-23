use laravel::crypt::Encrypted;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// The company's own email service, which sends what guests get. A company has one at most.
#[model]
pub struct EmailAccount {
    pub id: u64,
    /// Who the emails come from.
    pub address: String,
    pub server: String,
    pub port: i32,
    pub username: String,
    #[serde(skip)]
    pub password: Encrypted<String>,
    /// When an Admin said that the test email arrived. Guests' emails go through it only after that.
    pub confirmed_at: Option<Timestamp>,
    /// Why it doesn't work at the moment. Tourkada's own service sends the emails meanwhile.
    pub problem: Option<String>,
    #[serde(skip)]
    pub problem_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(EmailAccount)]
pub struct EmailAccountFactory;

impl EmailAccountFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<EmailAccount> {
        create!(EmailAccount {
            address: "trips@example.com",
            server: "smtp.example.com",
            port: 465,
            username: "trips@example.com",
            password: "correct horse",
            confirmed_at: laravel::now(),
        })
    }
}
