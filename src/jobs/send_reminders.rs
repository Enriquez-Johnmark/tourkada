use laravel::queue::{Queueable, job};

use crate::actions::{guest_emails, payments};
use crate::tenancy::{self, Tenant};

/// Remind the guests of every company whose trip is near, and write to those who are back. Safe to run any number of times.
#[derive(Queueable)]
pub struct SendReminders;

#[job]
impl SendReminders {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            tenancy::within(Tenant::Company(id), async || {
                guest_emails::remind().await?;
                guest_emails::after_trips().await?;
                payments::remind(guest_emails::REMINDER_DAYS).await
            })
            .await
        })
        .await
    }
}
