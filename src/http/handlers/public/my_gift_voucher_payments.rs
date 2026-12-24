use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::url;
use laravel::validation::invalid;

use crate::actions::online_payments::{self, Started};
use crate::connection;
use crate::http::handlers::public::{my_gift_vouchers, my_online_payments};
use crate::models::{OnlinePayment, OnlinePaymentStatus};

const RECEIVED: &str = "Thank you! We received your payment, and the voucher works from now on.";

/// Go to the provider's page.
pub async fn store(Params((company, id)): Params<(String, u64)>, request: Request) -> laravel::Result<Response> {
    for (key, limit) in [
        (format!("online-voucher-payments:{id}"), Limit::per(20, 1.hour())),
        (
            format!("online-payments:{}", connection::of(&request)),
            Limit::per(40, 1.hour()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(status => "There were too many tries. Wait a while, then try again.");
        }
    }

    let text = match online_payments::start_for_voucher(id).await? {
        Started::Page(address) => return Ok(inertia::location(address)?.into_response()),
        Started::Paid => RECEIVED,
        Started::Failed => my_online_payments::FAILED,
    };
    inertia::flash("toast", text)?;

    Ok(Redirect::to(url::signed_route(my_gift_vouchers::show, (company, id))?).into_response())
}

/// The buyer comes back from the provider. We ask there what happened, because anyone can open this address.
pub async fn show(Params((company, id, reference)): Params<(String, u64, String)>) -> laravel::Result<Redirect> {
    let page = OnlinePayment::query()
        .filter(OnlinePayment::reference.eq(reference.as_str()) & OnlinePayment::gift_voucher_id.eq(id))
        .first()
        .await?
        .or_abort(404)?;
    let text = match my_online_payments::ask(&page).await? {
        OnlinePaymentStatus::Paid => RECEIVED,
        _ => my_online_payments::NOTHING_YET,
    };
    inertia::flash("toast", text)?;

    Ok(Redirect::to(url::signed_route(my_gift_vouchers::show, (company, id))?))
}
