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
pub const FAILED: &str = "Paying online doesn’t work at the moment. Try again later, or choose another way.";
pub const NOTHING_YET: &str = "We haven’t received a payment yet. If you did pay, we email you in a few minutes.";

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
        Started::Failed => FAILED,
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
    let text = match ask(&page).await? {
        OnlinePaymentStatus::Paid => RECEIVED,
        _ => NOTHING_YET,
    };
    inertia::flash("toast", text)?;

    Ok(Redirect::to(url::signed_route(my_payments::show, (company, id))?))
}

/// Ask the provider. Whoever keeps reloading reads what we know already.
pub async fn ask(page: &OnlinePayment) -> laravel::Result<OnlinePaymentStatus> {
    let key = format!("online-answers:{}", page.reference);

    if rate_limit::attempt(&key, Limit::per(20, 10.minutes())).await?.is_err() {
        return Ok(page.status);
    }

    online_payments::check(page.id).await
}
