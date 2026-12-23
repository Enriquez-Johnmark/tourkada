use laravel::context;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{audit, news};
use crate::models::Subscriber;

/// Where someone says yes to the news, or stops it. The signed link in an email leads here, and opening it changes
/// nothing, because programs that check emails open links too.
pub async fn show(Params((_, id)): Params<(String, u64)>) -> laravel::Result<Page> {
    let subscriber = Subscriber::find(id).await?;

    Ok(inertia::render(
        "public/MyNews",
        props! {
            // Nothing for someone who stopped it, or never answered...
            "is_confirmed" => subscriber.map(|subscriber| subscriber.confirmed_at.is_some()),
        },
    ))
}

pub async fn update(Params((_, id)): Params<(String, u64)>) -> laravel::Result<Redirect> {
    context::add_hidden(audit::CUSTOMER, true);
    news::confirm(id).await?;

    Ok(Redirect::back())
}

pub async fn destroy(Params((_, id)): Params<(String, u64)>) -> laravel::Result<Redirect> {
    context::add_hidden(audit::CUSTOMER, true);
    news::stop(None, id).await?;

    Ok(Redirect::back())
}
