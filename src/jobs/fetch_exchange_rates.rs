use laravel::queue::{Queueable, job};

use crate::exchange_rates;

/// Get the newest guide rates. Safe to run any number of times.
#[derive(Queueable)]
pub struct FetchExchangeRates;

#[job]
impl FetchExchangeRates {
    async fn handle(self) -> laravel::Result<()> {
        exchange_rates::fetch().await
    }
}
