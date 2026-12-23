use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::online_payments;
use crate::gateways::{self, Keys};
use crate::http::handlers::payment_ways;
use crate::models::{PortalPolicy, Provider, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct PaymentAccountForm {
    provider: Provider,
    #[serde(default)]
    is_test: bool,
    #[validate(max_length(200), label = "secret key")]
    secret_key: Option<String>,
    #[validate(max_length(200), label = "public key")]
    public_key: Option<String>,
    #[serde(default)]
    methods: Vec<String>,
}

pub async fn create() -> Page {
    let methods: Vec<Value> = gateways::METHODS
        .iter()
        .map(|(id, name)| json!({ "id": id, "name": name }))
        .collect();

    inertia::render(
        "settings/OnlinePayments",
        props! { "methods" => methods, "has_practice" => gateways::has_practice() },
    )
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<PaymentAccountForm>,
) -> laravel::Result<Redirect> {
    let secret_key = form.secret_key.unwrap_or_default();
    let is_practice = form.provider == Provider::Practice;

    if !is_practice && secret_key.is_empty() {
        invalid!(secret_key => "Paste the secret key.");
    }

    if form.provider == Provider::Maya && form.public_key.is_none() {
        invalid!(public_key => "Paste the public key.");
    }

    if form.provider == Provider::Paymongo {
        let start = if form.is_test { "sk_test_" } else { "sk_live_" };

        if !secret_key.starts_with(start) {
            invalid!(secret_key => format!("This key has to start with {start}."));
        }

        if form.methods.is_empty()
            || !form
                .methods
                .iter()
                .all(|method| gateways::METHODS.iter().any(|(id, _)| id == method))
        {
            invalid!(methods => "Choose what guests can pay with.");
        }
    }

    let is_test = form.is_test && !is_practice;
    online_payments::connect(
        &actor,
        Keys {
            provider: form.provider,
            is_test,
            secret_key,
            public_key: form.public_key.filter(|_| form.provider == Provider::Maya),
            methods: form.methods,
        },
    )
    .await?;
    inertia::flash(
        "toast",
        if is_test {
            "The test keys work. Now try a payment."
        } else {
            "It works. Guests can pay online now."
        },
    )?;

    Ok(redirect!(payment_ways::index))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    online_payments::disconnect(&actor).await?;
    inertia::flash("toast", "Guests can't pay online any more.")?;

    Ok(redirect!(payment_ways::index))
}
