use laravel::mail;
use laravel::queue::{Queueable, job};

use crate::actions::conversations;
use crate::tenancy::{self, Tenant};

/// Tell the office that a customer still waits for an answer.
#[derive(Queueable)]
pub struct AlertOffice {
    pub company_id: u64,
    pub message_id: u64,
}

#[job(tries = 5, backoff = [1.minute(), 5.minutes(), 30.minutes(), 2.hours()])]
impl AlertOffice {
    async fn handle(self) -> laravel::Result<()> {
        let alert = tenancy::within(Tenant::Company(self.company_id), async || {
            conversations::prepare_alert(self.message_id).await
        })
        .await?;

        // Outside the transaction, so a slow email service doesn't keep the database waiting...
        if let Some((address, alert)) = alert {
            mail::to(address.as_str()).send(alert).await?;
        }

        Ok(())
    }
}
