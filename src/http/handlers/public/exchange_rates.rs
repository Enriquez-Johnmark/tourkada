use laravel::prelude::*;

use crate::exchange_rates::{self, Rates};

/// Only a guest who wants to see another currency asks for these.
pub async fn index() -> laravel::Result<Json<Option<Rates>>> {
    Ok(Json(exchange_rates::current().await?))
}
