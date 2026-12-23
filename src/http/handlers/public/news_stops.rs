use laravel::context;
use laravel::prelude::*;

use crate::actions::{audit, news};

/// The "Unsubscribe" button of the email program itself (RFC 8058). It has no session, so the signature of the address
/// is what lets it in.
pub async fn store(Params((_, id)): Params<(String, u64)>) -> laravel::Result<StatusCode> {
    context::add_hidden(audit::CUSTOMER, true);
    news::stop(None, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
