use laravel::queue::{Queueable, job};

use crate::actions::guest_emails;
use crate::tenancy::{self, Tenant};

/// Remind the guests of every company whose trip is near. Safe to run any number of times.
#[derive(Queueable)]
pub struct SendReminders;

#[job]
impl SendReminders {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            tenancy::within(Tenant::Company(id), async || guest_emails::remind().await).await
        })
        .await
    }
}
