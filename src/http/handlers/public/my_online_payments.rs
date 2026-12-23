use laravel::http::IntoResponse;
use laravel::http::Response;
use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::url;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::online_payments::{self, Started};
use crate::connection;
use crate::http::handlers::public::my_payments;
use crate::models::{OnlinePayment, OnlinePaymentStatus};

#[laravel::input]
#[validate(anyone)]
pub struct MyOnlinePaymentForm {
    /// Everything that is left, and not only what is due now.
    #[serde(default)]
    pays_all: bool,
}

const RECEIVED: &str = "Thank you! We received your payment.";

/// Go to the provider's page.
pub async fn store(
    Params((company, id)): Params<(String, u64)>,
    input: ValidRequest<MyOnlinePaymentForm>,
) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();

    for (key, limit) in [
        (format!("online-payments:{id}"), Limit::per(20, 1.hour())),
        (
            format!("online-payments:{}", connection::of(&request)),
            Limit::per(40, 1.hour()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(status => "There were too many tries. Wait a while, then try again.");
        }
    }

    let text = match online_payments::start(id, form.pays_all).await? {
        Started::Page(address) => return Ok(inertia::location(address)?.into_response()),
        Started::Paid => RECEIVED,
        Started::Failed => "Paying online doesn’t work at the moment. Try again later, or choose another way.",
    };
    inertia::flash("toast", text)?;

    Ok(Redirect::to(url::signed_route(my_payments::show, (company, id))?).into_response())
}

/// The guest comes back from the provider. We ask there what happened, because anyone can open this address.
pub async fn show(Params((company, id, reference)): Params<(String, u64, String)>) -> laravel::Result<Redirect> {
    let page = OnlinePayment::query()
        .filter(OnlinePayment::reference.eq(reference.as_str()) & OnlinePayment::booking_id.eq(id))
        .first()
        .await?
        .or_abort(404)?;
    // Whoever keeps reloading reads what we know already...
    let may_ask = rate_limit::attempt(&format!("online-answers:{reference}"), Limit::per(20, 10.minutes()))
        .await?
        .is_ok();
    let status = if may_ask {
        online_payments::check(page.id).await?
    } else {
        page.status
    };
    let text = match status {
        OnlinePaymentStatus::Paid => RECEIVED,
        _ => "We haven’t received a payment yet. If you did pay, we email you in a few minutes.",
    };
    inertia::flash("toast", text)?;

    Ok(Redirect::to(url::signed_route(my_payments::show, (company, id))?))
}
