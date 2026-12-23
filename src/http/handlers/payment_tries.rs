use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;

use crate::actions::online_payments;
use crate::http::handlers::payment_ways;
use crate::models::{OnlinePayment, OnlinePaymentStatus};

/// Go to the provider's page with test money.
pub async fn store() -> laravel::Result<HttpResponse> {
    let account = online_payments::account().await?.or_abort(404)?;

    inertia::location(online_payments::try_out(account).await?)
}

/// The Admin comes back from the provider.
pub async fn show(Params(reference): Params<String>) -> laravel::Result<Redirect> {
    let page = OnlinePayment::query()
        .filter(OnlinePayment::reference.eq(reference) & OnlinePayment::booking_id.is_null())
        .first()
        .await?
        .or_abort(404)?;
    let text = match online_payments::check(page.id).await? {
        OnlinePaymentStatus::Paid => "The test payment arrived. Now enter your live keys.",
        _ => "No test payment arrived. You can try again.",
    };
    inertia::flash("toast", text)?;

    Ok(redirect!(payment_ways::index))
}
