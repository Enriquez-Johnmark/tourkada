//! The payment providers, each behind the same few questions, such as: open a page to pay on, ask what happened there,
//! and close it. Nothing that a browser or a stranger says counts as a payment. Only the provider's own answer does.

use laravel::cache;
use laravel::config::Config;
use laravel::config::app::Environment;
use laravel::http::client::{self, PendingRequest, Response};
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{DisputeStatus, PaymentAccount, Provider};
use crate::philippine_time;

/// A page to pay on stays open this long.
pub const OPEN_MINUTES: i64 = 60;

/// What PayMongo can offer. The company has to switch each one on there too.
pub const METHODS: [(&str, &str); 5] = [
    ("card", "Card"),
    ("gcash", "GCash"),
    ("paymaya", "Maya"),
    ("grab_pay", "GrabPay"),
    ("qrph", "QR Ph"),
];

const PAYMONGO: &str = "https://api.paymongo.com/v1";
/// PayMongo calls this one an early release, so its answers can change.
const PAYMONGO_DISPUTES: &str = "https://api.paymongo.com/v2";
const XENDIT: &str = "https://api.xendit.co";
/// With 100 on each, so an account with many of them never keeps us busy.
const DISPUTE_PAGES: u32 = 5;

const XENDIT_VERSION: &str = "2024-11-11";

/// What it takes to talk to a provider. It is never shown or logged.
pub struct Keys {
    pub provider: Provider,
    pub is_test: bool,
    pub secret_key: String,
    pub public_key: Option<String>,
    pub methods: Vec<String>,
}

impl From<&PaymentAccount> for Keys {
    fn from(account: &PaymentAccount) -> Self {
        Self {
            provider: account.provider,
            is_test: account.is_test,
            secret_key: account.secret_key.as_deref().cloned().unwrap_or_default(),
            public_key: account.public_key.as_deref().cloned(),
            methods: account.methods.to_vec(),
        }
    }
}

pub struct NewPage {
    pub reference: String,
    /// What the guest reads there. It never names a guest.
    pub title: String,
    pub amount_centavos: i64,
    /// Where the provider sends the guest afterwards, whatever happened.
    pub return_url: String,
}

pub struct OpenPage {
    pub provider_reference: String,
    pub url: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Paid {
        /// The provider's number for this payment.
        id: String,
        amount_centavos: i64,
    },
    Open,
    Closed,
}

/// Why a provider didn't do what we asked.
#[derive(Debug)]
pub enum Trouble {
    /// It said no, such as for a wrong key. The text is for the company.
    Refused(String),
    /// No answer, or none that we understand. Try again later.
    Silent(String),
}

impl Trouble {
    pub fn text(&self, provider: Provider) -> String {
        let name = provider.name();

        match self {
            Self::Refused(text) => format!("{name} says: {text}"),
            Self::Silent(_) => format!("{name} didn't answer. Try again in a few minutes."),
        }
    }
}

type Outcome<T> = Result<T, Trouble>;

/// Whether the pretend provider exists here.
pub fn has_practice() -> bool {
    allows_practice(&laravel::config())
}

fn allows_practice(config: &Config) -> bool {
    config.app.env != Environment::Production
}

pub async fn open(keys: &Keys, page: &NewPage) -> Outcome<OpenPage> {
    let NewPage {
        reference,
        title,
        amount_centavos,
        return_url,
    } = page;

    let (answer, id, link) = match keys.provider {
        Provider::Paymongo => (
            ask_for(
                paymongo(keys)
                    .post("/checkout_sessions")
                    .header("Idempotency-Key", reference)
                    .json(json!({ "data": { "attributes": {
                        "line_items": [{
                            "name": title,
                            "amount": amount_centavos,
                            "currency": "PHP",
                            "quantity": 1,
                        }],
                        "payment_method_types": keys.methods,
                        "description": title,
                        "reference_number": reference,
                        "success_url": return_url,
                        "cancel_url": return_url,
                    } } })),
            )
            .await?,
            "/data/id",
            "/data/attributes/checkout_url",
        ),
        Provider::Maya => (
            ask_for(
                maya(keys, keys.public_key.as_deref().unwrap_or_default())
                    .post("/checkout/v1/checkouts")
                    .json(json!({
                        "totalAmount": { "value": pesos(*amount_centavos), "currency": "PHP" },
                        "items": [{
                            "name": title,
                            "quantity": 1,
                            "totalAmount": { "value": pesos(*amount_centavos) },
                        }],
                        "requestReferenceNumber": reference,
                        "redirectUrl": { "success": return_url, "failure": return_url, "cancel": return_url },
                    })),
            )
            .await?,
            "/checkoutId",
            "/redirectUrl",
        ),
        Provider::Xendit => (
            ask_for(xendit(keys).post("/sessions").json(json!({
                "reference_id": reference,
                "session_type": "PAY",
                "mode": "PAYMENT_LINK",
                "currency": "PHP",
                "country": "PH",
                "amount": pesos(*amount_centavos),
                "description": title,
                "expires_at": (laravel::now().timestamp() + OPEN_MINUTES.minutes()).to_string(),
                "success_return_url": return_url,
                "cancel_return_url": return_url,
            })))
            .await?,
            "/payment_session_id",
            "/payment_link_url",
        ),
        Provider::Practice => return practice::open(page).await,
    };

    Ok(OpenPage {
        provider_reference: text(&answer, id)?,
        url: text(&answer, link)?,
    })
}

pub async fn ask(keys: &Keys, reference: &str, provider_reference: &str) -> Outcome<Answer> {
    match keys.provider {
        Provider::Paymongo => {
            let answer = ask_for(paymongo(keys).get(format!("/checkout_sessions/{provider_reference}"))).await?;
            let payments = answer.pointer("/data/attributes/payments").and_then(Value::as_array);

            for payment in payments.into_iter().flatten() {
                if payment.pointer("/attributes/status") == Some(&json!("paid")) {
                    in_pesos(payment.pointer("/attributes/currency"))?;

                    return Ok(Answer::Paid {
                        id: text(payment, "/id")?,
                        amount_centavos: payment
                            .pointer("/attributes/amount")
                            .and_then(Value::as_i64)
                            .ok_or_else(unknown)?,
                    });
                }
            }

            Ok(match text(&answer, "/data/attributes/status")?.as_str() {
                "expired" => Answer::Closed,
                _ => Answer::Open,
            })
        }
        Provider::Maya => {
            let response =
                send(maya(keys, &keys.secret_key).get(format!("/payments/v1/payment-rrns/{reference}"))).await?;

            // Nobody started to pay yet...
            if response.status() == 404 {
                return Ok(Answer::Open);
            }

            let payments = read(&response)?;

            for payment in payments.as_array().ok_or_else(unknown)? {
                if payment["status"] == "PAYMENT_SUCCESS" {
                    in_pesos(payment.get("currency"))?;

                    return Ok(Answer::Paid {
                        id: text(payment, "/id")?,
                        amount_centavos: centavos(&payment["amount"])?,
                    });
                }
            }

            // A failed card can be tried again on the same page, so only time closes it...
            Ok(Answer::Open)
        }
        Provider::Xendit => {
            let session = ask_for(xendit(keys).get(format!("/sessions/{provider_reference}"))).await?;

            match text(&session, "/status")?.as_str() {
                "COMPLETED" => {
                    let id = text(&session, "/payment_id")?;
                    let payment = ask_for(
                        xendit(keys)
                            .get(format!("/v3/payments/{id}"))
                            .header("api-version", XENDIT_VERSION),
                    )
                    .await?;

                    if payment["status"] != "SUCCEEDED" {
                        return Ok(Answer::Open);
                    }

                    in_pesos(payment.get("currency"))?;

                    Ok(Answer::Paid {
                        id,
                        amount_centavos: centavos(&payment["request_amount"])?,
                    })
                }
                "EXPIRED" | "CANCELED" => Ok(Answer::Closed),
                _ => Ok(Answer::Open),
            }
        }
        Provider::Practice => practice::ask(reference).await,
    }
}

/// Make sure that nobody can pay on this page any more. Answers whether that is certain: a provider refuses while a
/// payment is on its way, and Maya only lets time close a page.
pub async fn close(keys: &Keys, provider_reference: &str) -> Outcome<bool> {
    let request = match keys.provider {
        Provider::Paymongo => paymongo(keys).post(format!("/checkout_sessions/{provider_reference}/expire")),
        Provider::Xendit => xendit(keys).post(format!("/sessions/{provider_reference}/cancel")),
        Provider::Maya => return Ok(false),
        Provider::Practice => return Ok(true),
    };

    Ok(send(request).await?.successful())
}

pub struct NewRefund {
    pub reference: String,
    /// The provider's number of the payment.
    pub payment: String,
    pub amount_centavos: i64,
}

/// What a provider says about a refund. The text is its own number for it.
#[derive(Debug, PartialEq, Eq)]
pub enum GivenBack {
    Done(String),
    OnItsWay(String),
    Failed,
}

/// Ask for money to go back to the guest. Call it once for a reference.
pub async fn refund(keys: &Keys, new: &NewRefund) -> Outcome<GivenBack> {
    let NewRefund {
        reference,
        payment,
        amount_centavos,
    } = new;

    match keys.provider {
        Provider::Paymongo => {
            let answer = ask_for(
                paymongo(keys)
                    .post("/refunds")
                    .header("Idempotency-Key", reference)
                    .json(json!({ "data": { "attributes": {
                        "amount": amount_centavos,
                        "payment_id": payment,
                        "reason": "requested_by_customer",
                        "notes": reference,
                    } } })),
            )
            .await?;

            of_paymongo(&answer["data"])
        }
        Provider::Xendit => of_xendit(
            &ask_for(
                xendit(keys)
                    .post("/v3/refunds")
                    .header("api-version", XENDIT_VERSION)
                    .json(json!({
                        "reference_id": reference,
                        "payment_id": payment,
                        "amount": pesos(*amount_centavos),
                        "reason": "REQUESTED_BY_CUSTOMER",
                    })),
            )
            .await?,
        ),
        Provider::Practice => Ok(GivenBack::Done(reference.clone())),
        Provider::Maya => Err(by_hand()),
    }
}

/// What became of a refund that has a number.
pub async fn ask_refund(keys: &Keys, number: &str) -> Outcome<GivenBack> {
    match keys.provider {
        Provider::Paymongo => of_paymongo(&ask_for(paymongo(keys).get(format!("/refunds/{number}"))).await?["data"]),
        Provider::Xendit => of_xendit(
            &ask_for(
                xendit(keys)
                    .get(format!("/v3/refunds/{number}"))
                    .header("api-version", XENDIT_VERSION),
            )
            .await?,
        ),
        Provider::Practice => Ok(GivenBack::Done(number.to_owned())),
        Provider::Maya => Err(by_hand()),
    }
}

/// Look for a refund whose answer never reached us, among those of its payment.
pub async fn find_refund(keys: &Keys, payment: &str, reference: &str) -> Outcome<Option<GivenBack>> {
    match keys.provider {
        Provider::Paymongo => {
            let answer = ask_for(paymongo(keys).get(format!("/refunds?data.attributes.payment_id={payment}"))).await?;
            let refunds = answer["data"].as_array().ok_or_else(unknown)?;

            refunds
                .iter()
                .find(|refund| refund["attributes"]["notes"] == reference)
                .map(of_paymongo)
                .transpose()
        }
        Provider::Xendit => {
            let answer = ask_for(
                xendit(keys)
                    .get(format!("/v3/refunds?payment_id={payment}"))
                    .header("api-version", XENDIT_VERSION),
            )
            .await?;
            let refunds = answer.as_array().ok_or_else(unknown)?;

            refunds
                .iter()
                .find(|refund| refund["reference_id"] == reference)
                .map(of_xendit)
                .transpose()
        }
        Provider::Practice => Ok(Some(GivenBack::Done(reference.to_owned()))),
        Provider::Maya => Err(by_hand()),
    }
}

/// Money that came in on a page, and what the provider says became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The provider's number for this payment.
    pub id: String,
    pub amount_centavos: i64,
    pub returned: Returned,
    /// The last day that some of it went back.
    pub returned_on: Option<Date>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Returned {
    Centavos(i64),
    /// Some of it or all of it. The provider doesn't say.
    Unclear,
}

/// Everything that the provider has for a page, also after it closed. Nothing means that it doesn't say.
pub async fn look(keys: &Keys, reference: &str, provider_reference: &str) -> Outcome<Option<Vec<Held>>> {
    let mut held = Vec::new();

    match keys.provider {
        Provider::Paymongo => {
            let answer = ask_for(paymongo(keys).get(format!("/checkout_sessions/{provider_reference}"))).await?;
            let payments = answer.pointer("/data/attributes/payments").and_then(Value::as_array);

            for payment in payments.into_iter().flatten() {
                if matches!(text(payment, "/attributes/status")?.as_str(), "pending" | "failed") {
                    continue;
                }

                in_pesos(payment.pointer("/attributes/currency"))?;
                let id = text(payment, "/id")?;
                let refunds = ask_for(paymongo(keys).get(format!("/refunds?data.attributes.payment_id={id}"))).await?;
                let (mut returned, mut returned_on) = (0, None);

                for refund in refunds["data"].as_array().ok_or_else(unknown)? {
                    if refund["attributes"]["status"] == "succeeded" {
                        returned += refund["attributes"]["amount"].as_i64().ok_or_else(unknown)?;
                        returned_on = returned_on.max(day(&refund["attributes"]["created_at"]));
                    }
                }

                held.push(Held {
                    id,
                    amount_centavos: payment
                        .pointer("/attributes/amount")
                        .and_then(Value::as_i64)
                        .ok_or_else(unknown)?,
                    returned: Returned::Centavos(returned),
                    returned_on,
                });
            }
        }
        Provider::Maya => {
            let response =
                send(maya(keys, &keys.secret_key).get(format!("/payments/v1/payment-rrns/{reference}"))).await?;

            // Nobody ever tried to pay, or it is too long ago...
            if response.status() == 404 {
                return Ok(None);
            }

            for payment in read(&response)?.as_array().ok_or_else(unknown)? {
                let status = text(payment, "/status")?;

                if !matches!(status.as_str(), "PAYMENT_SUCCESS" | "REFUNDED" | "VOIDED") {
                    continue;
                }

                in_pesos(payment.get("currency"))?;
                let amount_centavos = centavos(&payment["amount"])?;
                held.push(Held {
                    id: text(payment, "/id")?,
                    amount_centavos,
                    returned: match status.as_str() {
                        "REFUNDED" => Returned::Unclear,
                        "VOIDED" => Returned::Centavos(amount_centavos),
                        _ => Returned::Centavos(0),
                    },
                    returned_on: None,
                });
            }
        }
        Provider::Xendit => {
            let session = ask_for(xendit(keys).get(format!("/sessions/{provider_reference}"))).await?;

            if session["status"] != "COMPLETED" {
                return Ok(Some(held));
            }

            let id = text(&session, "/payment_id")?;
            let ask = |address: String| ask_for(xendit(keys).get(address).header("api-version", XENDIT_VERSION));
            let payment = ask(format!("/v3/payments/{id}")).await?;

            if text(&payment, "/status")? != "SUCCEEDED" {
                return Ok(None);
            }

            in_pesos(payment.get("currency"))?;
            let refunds = ask(format!("/v3/refunds?payment_id={id}")).await?;
            let (mut returned, mut returned_on) = (0, None);

            for refund in refunds.as_array().ok_or_else(unknown)? {
                if refund["status"] == "SUCCEEDED" {
                    returned += centavos(&refund["amount"])?;
                    returned_on = returned_on.max(day(&refund["created"]));
                }
            }

            held.push(Held {
                id,
                amount_centavos: centavos(&payment["request_amount"])?,
                returned: Returned::Centavos(returned),
                returned_on,
            });
        }
        Provider::Practice => {
            let Some(page) = practice::find(reference).await.map_err(practice::silent)? else {
                return Ok(None);
            };

            if page.is_paid {
                held.push(Held {
                    id: reference.to_owned(),
                    amount_centavos: page.amount_centavos,
                    returned: Returned::Centavos(0),
                    returned_on: None,
                });
            }
        }
    }

    Ok(Some(held))
}

/// A guest who asked their bank for the money back, as the provider tells it.
#[derive(Clone, Debug)]
pub struct Dispute {
    /// The provider's number for it.
    pub reference: String,
    /// The provider's number of the payment.
    pub payment: String,
    pub amount_centavos: i64,
    pub reason: Option<String>,
    pub status: DisputeStatus,
    pub opened_at: Timestamp,
    pub answer_by: Option<Timestamp>,
}

/// The newest disputes of the whole account, also of payments that have nothing to do with Tourkada.
pub async fn disputes(keys: &Keys) -> Outcome<Vec<Dispute>> {
    let mut disputes = Vec::new();

    match keys.provider {
        Provider::Paymongo => {
            for page in 1..=DISPUTE_PAGES {
                let answer =
                    ask_for(api(PAYMONGO_DISPUTES, &keys.secret_key).get(format!("/disputes?limit=100&page={page}")))
                        .await?;

                for dispute in answer["data"].as_array().ok_or_else(unknown)? {
                    disputes.push(Dispute {
                        reference: text(dispute, "/dispute_id")?,
                        payment: text(dispute, "/transaction_data/id")?,
                        amount_centavos: dispute["dispute_amount"].as_i64().ok_or_else(unknown)?,
                        reason: words(&dispute["reason"]),
                        status: match text(dispute, "/status")?.as_str() {
                            "needs_response" => DisputeStatus::NeedsAnswer,
                            "won" | "withdrawn" | "invalid_filing" => DisputeStatus::Won,
                            "lost" => DisputeStatus::Lost,
                            _ => DisputeStatus::UnderReview,
                        },
                        opened_at: moment(&dispute["disputed_at"]).ok_or_else(unknown)?,
                        answer_by: moment(&dispute["soonest_deadline"]["deadline_at"]),
                    });
                }

                if answer["has_more"] != true {
                    break;
                }
            }
        }
        Provider::Xendit => {
            let mut cursor = String::new();

            for _ in 0..DISPUTE_PAGES {
                let answer = ask_for(xendit(keys).get(format!("/v1/disputes?limit=100{cursor}"))).await?;

                for dispute in answer["data"].as_array().ok_or_else(unknown)? {
                    disputes.push(Dispute {
                        reference: text(dispute, "/id")?,
                        payment: text(dispute, "/payment_id")?,
                        amount_centavos: centavos(&dispute["amount"]["initial"])?,
                        reason: words(&dispute["category"]["slug"]).or_else(|| words(&dispute["category"])),
                        status: match text(dispute, "/status")?.as_str() {
                            "ACTION_REQUIRED" => DisputeStatus::NeedsAnswer,
                            "WON" => DisputeStatus::Won,
                            "LOST" => DisputeStatus::Lost,
                            _ => DisputeStatus::UnderReview,
                        },
                        opened_at: moment(&dispute["created_at"]).ok_or_else(unknown)?,
                        answer_by: moment(&dispute["due_date"]),
                    });
                }

                let next = answer.pointer("/pagination/next_cursor").and_then(Value::as_str);

                match next {
                    Some(next) if answer.pointer("/pagination/has_more") == Some(&json!(true)) => {
                        cursor = format!("&cursor={next}");
                    }
                    _ => break,
                }
            }
        }
        Provider::Practice | Provider::Maya => {}
    }

    Ok(disputes)
}

/// A reason such as "duplicate_charge", as people write it.
fn words(code: &Value) -> Option<String> {
    let text = code.as_str()?.replace(['_', '-'], " ").to_lowercase();
    let mut letters = text.chars();
    let first = letters.next()?;

    Some(first.to_uppercase().chain(letters).take(200).collect())
}

fn day(value: &Value) -> Option<Date> {
    philippine_time::day_of(moment(value)?).ok()
}

/// A moment as text, or in seconds.
fn moment(value: &Value) -> Option<Timestamp> {
    match value {
        Value::String(text) => text.parse().ok(),
        _ => Timestamp::from_second(value.as_i64()?).ok(),
    }
}

fn of_paymongo(refund: &Value) -> Outcome<GivenBack> {
    let number = text(refund, "/id")?;

    Ok(match text(refund, "/attributes/status")?.as_str() {
        "succeeded" => GivenBack::Done(number),
        "failed" => GivenBack::Failed,
        _ => GivenBack::OnItsWay(number),
    })
}

fn of_xendit(refund: &Value) -> Outcome<GivenBack> {
    let number = text(refund, "/refund_id")?;

    Ok(match text(refund, "/status")?.as_str() {
        "SUCCEEDED" => GivenBack::Done(number),
        "FAILED" => GivenBack::Failed,
        _ => GivenBack::OnItsWay(number),
    })
}

fn by_hand() -> Trouble {
    Trouble::Refused("give the money back in your account there.".to_owned())
}

fn paymongo(keys: &Keys) -> PendingRequest {
    api(PAYMONGO, &keys.secret_key)
}

fn xendit(keys: &Keys) -> PendingRequest {
    api(XENDIT, &keys.secret_key)
}

fn maya(keys: &Keys, key: &str) -> PendingRequest {
    let address = if keys.is_test {
        "https://pg-sandbox.paymaya.com"
    } else {
        "https://pg.paymaya.com"
    };

    api(address, key)
}

/// All three take the key as the name of a sign-in without a password.
fn api(address: &str, key: &str) -> PendingRequest {
    client::base_url(address)
        .basic_auth(key, "")
        .accept_json()
        .timeout(12.seconds())
}

async fn send(request: PendingRequest) -> Outcome<Response> {
    let response = request.await.map_err(|error| Trouble::Silent(error.to_string()))?;

    if response.server_error() || response.status() == 429 {
        return Err(Trouble::Silent(format!("answered {}", response.status())));
    }

    Ok(response)
}

async fn ask_for(request: PendingRequest) -> Outcome<Value> {
    read(&send(request).await?)
}

/// The answer, or the provider's own words about what is wrong.
fn read(response: &Response) -> Outcome<Value> {
    let answer = response.json::<Value>().unwrap_or_default();

    if response.successful() {
        return Ok(answer);
    }

    if response.status() == 401 || response.status() == 403 {
        return Err(Trouble::Refused("this key isn't right.".to_owned()));
    }

    let words = ["/errors/0/detail", "/message", "/error/message"]
        .iter()
        .find_map(|place| answer.pointer(place)?.as_str())
        .unwrap_or("this payment isn't possible.");

    Err(Trouble::Refused(words.chars().take(200).collect()))
}

fn text(answer: &Value, place: &str) -> Outcome<String> {
    answer
        .pointer(place)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(unknown)
}

fn unknown() -> Trouble {
    Trouble::Silent("the answer isn't what its documentation says".to_owned())
}

fn in_pesos(currency: Option<&Value>) -> Outcome<()> {
    if currency.and_then(Value::as_str) == Some("PHP") {
        Ok(())
    } else {
        Err(unknown())
    }
}

/// Maya and Xendit count in pesos, and we count in centavos.
fn pesos(centavos: i64) -> Value {
    if centavos % 100 == 0 {
        json!(centavos / 100)
    } else {
        json!(centavos as f64 / 100.0)
    }
}

/// Pesos as a number or as text, such as 100, "100" or 100.5.
fn centavos(amount: &Value) -> Outcome<i64> {
    let amount = amount.as_str().map_or_else(|| amount.to_string(), str::to_owned);
    let (whole, rest) = amount.split_once('.').unwrap_or((&amount, ""));
    let rest = rest.trim_end_matches('0');

    if whole.is_empty() || rest.len() > 2 {
        return Err(unknown());
    }

    format!("{whole}{rest:0<2}").parse().map_err(|_| unknown())
}

/// A provider that only pretends, for a computer without an account anywhere.
pub mod practice {
    use super::*;

    #[derive(Serialize, Deserialize)]
    pub struct Practice {
        pub title: String,
        pub amount_centavos: i64,
        pub return_url: String,
        pub is_paid: bool,
    }

    pub async fn find(reference: &str) -> laravel::Result<Option<Practice>> {
        if !has_practice() {
            return Ok(None);
        }

        cache::get(&key(reference)).await
    }

    pub async fn save(reference: &str, practice: &Practice) -> laravel::Result<()> {
        cache::put(&key(reference), practice, (OPEN_MINUTES * 24).minutes()).await
    }

    pub(super) async fn open(page: &NewPage) -> Outcome<OpenPage> {
        if !has_practice() {
            return Err(Trouble::Refused("it doesn't exist here.".to_owned()));
        }

        let practice = Practice {
            title: page.title.clone(),
            amount_centavos: page.amount_centavos,
            return_url: page.return_url.clone(),
            is_paid: false,
        };
        save(&page.reference, &practice).await.map_err(silent)?;
        // The page is on the company's own address, like the one they come back to...
        let site: Vec<&str> = page.return_url.splitn(4, '/').take(3).collect();

        Ok(OpenPage {
            provider_reference: page.reference.clone(),
            url: format!("{}/practice-payment/{}", site.join("/"), page.reference),
        })
    }

    pub(super) async fn ask(reference: &str) -> Outcome<Answer> {
        Ok(match find(reference).await.map_err(silent)? {
            Some(practice) if practice.is_paid => Answer::Paid {
                id: reference.to_owned(),
                amount_centavos: practice.amount_centavos,
            },
            Some(_) => Answer::Open,
            None => Answer::Closed,
        })
    }

    fn key(reference: &str) -> String {
        format!("practice-payment:{reference}")
    }

    pub(super) fn silent(error: laravel::Error) -> Trouble {
        Trouble::Silent(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use laravel::config::{Config, Env};
    use serde_json::json;

    use super::{allows_practice, centavos, pesos};

    #[test]
    fn nobody_can_only_pretend_to_pay_on_the_live_server() {
        for (settings, is_allowed) in [
            // A server that doesn't say what it is counts as live...
            (None, false),
            (Some(("APP_ENV", "production")), false),
            (Some(("APP_ENV", "local")), true),
        ] {
            assert_eq!(
                allows_practice(&Config::from_env(&Env::from_iter(settings))),
                is_allowed,
                "{settings:?}"
            );
        }
    }

    #[test]
    fn pesos_and_centavos_never_lose_anything() {
        for (amount, sent) in [
            (10_000, json!(100)),
            (75_050, json!(750.5)),
            (12_345, json!(123.45)),
            (1, json!(0.01)),
        ] {
            assert_eq!(pesos(amount), sent);
            assert_eq!(centavos(&sent).unwrap(), amount);
        }

        assert_eq!(centavos(&json!("1000.00")).unwrap(), 100_000);
        assert_eq!(centavos(&json!("1000")).unwrap(), 100_000);

        for wrong in [json!(null), json!("a lot"), json!(1.005), json!("")] {
            assert!(centavos(&wrong).is_err(), "{wrong}");
        }
    }
}
