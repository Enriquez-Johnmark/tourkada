use laravel::queue::{Queueable, job};

use crate::actions::{email_accounts, news};
use crate::tenancy::{self, Tenant};

/// Send the news to one person. Who stopped them since is left out.
#[derive(Queueable)]
pub struct SendNews {
    pub company_id: u64,
    pub newsletter_id: u64,
    pub subscriber_id: u64,
}

#[job(tries = 5, backoff = [1.minute(), 5.minutes(), 30.minutes(), 2.hours()])]
impl SendNews {
    async fn handle(self) -> laravel::Result<()> {
        let email = tenancy::within(Tenant::Company(self.company_id), async || {
            news::prepare(self.newsletter_id, self.subscriber_id).await
        })
        .await?;

        // Outside the transaction, so a slow email service doesn't keep the database waiting...
        if let Some((address, email)) = email {
            email_accounts::send(self.company_id, address.as_str(), email).await?;
        }

        Ok(())
    }
}
