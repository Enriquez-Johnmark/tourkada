use laravel::queue::{Queueable, job};

use crate::actions::departure_alerts;
use crate::tenancy::{self, Tenant};

/// Tell each company's Managers what they have to decide, and close date changes nobody answered in time. Safe to run
/// any number of times.
#[derive(Queueable)]
pub struct CheckDepartures;

#[job]
impl CheckDepartures {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            tenancy::within(Tenant::Company(id), async || departure_alerts::check().await).await
        })
        .await
    }
}
