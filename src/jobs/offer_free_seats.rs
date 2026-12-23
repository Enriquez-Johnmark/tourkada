use laravel::queue::{Queueable, job};

use crate::actions::waiting_list;
use crate::tenancy::{self, Tenant};

/// Write to the people who wait for seats that are free now. Safe to run any number of times.
#[derive(Queueable)]
pub struct OfferFreeSeats;

#[job]
impl OfferFreeSeats {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            tenancy::within(Tenant::Company(id), async || waiting_list::offer().await).await
        })
        .await
    }
}
