use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// A business that takes cards and e-wallets for a company.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Paymongo,
    Maya,
    Xendit,
    /// Pretends to take money, to try the pages without an account anywhere. Never on the live server.
    Practice,
}

impl Provider {
    pub fn name(self) -> &'static str {
        match self {
            Self::Paymongo => "PayMongo",
            Self::Maya => "Maya",
            Self::Xendit => "Xendit",
            Self::Practice => "Practice",
        }
    }

    /// Whether we can ask it to give money back. Maya's own documentation for this isn't open to read, so there the
    /// company does it itself.
    pub fn gives_back(self) -> bool {
        self != Self::Maya
    }

    /// Whether we can ask it about disputes. Maya's documentation has no way to.
    pub fn tells_disputes(self) -> bool {
        self != Self::Maya
    }

    /// How a payment through it is written down, so nobody takes it for a transfer to the company's own Maya wallet.
    pub fn way(self) -> String {
        format!("{} (online)", self.name())
    }
}

/// The company's own account at a provider, with the keys that let Tourkada ask it for payments. A company has one in use.
#[model]
pub struct PaymentAccount {
    pub id: u64,
    pub provider: Provider,
    /// Only test money, so guests never see it.
    pub is_test: bool,
    /// Gone once the account is no longer used.
    #[serde(skip)]
    pub secret_key: Option<Encrypted<String>>,
    #[serde(skip)]
    pub public_key: Option<Encrypted<String>>,
    /// The last characters of the secret key, so an Admin can tell which one it is.
    pub key_ending: String,
    /// What guests may pay with. Only PayMongo asks us for it.
    pub methods: Json<Vec<String>>,
    pub tried_at: Option<Timestamp>,
    /// Why guests can't pay with it at the moment, in the provider's words.
    pub problem: Option<String>,
    pub retired_at: Option<Timestamp>,
    /// When someone asked to compare our records with the provider's.
    pub match_asked_at: Option<Timestamp>,
    /// When we last did, or tried to.
    pub matched_at: Option<Timestamp>,
    /// Why that didn't work, in the provider's words.
    pub match_problem: Option<String>,
    /// It refuses to tell us about disputes.
    #[default]
    pub hides_disputes: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(PaymentAccount)]
pub struct PaymentAccountFactory;

impl PaymentAccountFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<PaymentAccount> {
        create!(PaymentAccount {
            provider: Provider::Paymongo,
            is_test: false,
            secret_key: "sk_live_1234",
            key_ending: "1234",
            methods: Json(vec!["card".to_owned(), "gcash".to_owned()]),
        })
    }

    /// The company stopped using it, so it can have more of them.
    pub fn retired(self) -> Self {
        self.state(|account, _| account.retired_at(laravel::now().timestamp()))
    }
}
