use laravel::queue::{Queueable, job};

use crate::actions::{conversations, email_accounts};
use crate::models::GuestEmailStatus;
use crate::tenancy::{self, Tenant};

/// Email an answer to a customer who hasn't read it on the site.
#[derive(Queueable)]
pub struct SendAnswer {
    pub company_id: u64,
    pub message_id: u64,
}

#[job(tries = 5, backoff = [1.minute(), 5.minutes(), 30.minutes(), 2.hours()])]
impl SendAnswer {
    async fn handle(self) -> laravel::Result<()> {
        let company = Tenant::Company(self.company_id);
        let id = self.message_id;
        let Some((recipient, email)) = tenancy::within(company, async || conversations::prepare(id).await).await?
        else {
            return Ok(());
        };

        // Outside the transaction, so a slow email service doesn't keep the database waiting...
        email_accounts::send(self.company_id, recipient, email).await?;

        tenancy::within(company, async || conversations::mark(id, GuestEmailStatus::Sent).await).await
    }

    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        tenancy::within(Tenant::Company(self.company_id), async || {
            conversations::mark(self.message_id, GuestEmailStatus::Failed).await
        })
        .await
    }
}
