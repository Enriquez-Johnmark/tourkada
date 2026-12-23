use laravel::queue::{Queueable, job};

use crate::actions::{email_accounts, guest_emails};
use crate::models::GuestEmailStatus;
use crate::tenancy::{self, Tenant};

/// Send one email that `guest_emails::queue` wrote. What it says about the trip is read now, so it is up to date.
#[derive(Queueable)]
pub struct SendGuestEmail {
    pub company_id: u64,
    pub guest_email_id: u64,
}

#[job(tries = 5, backoff = [1.minute(), 5.minutes(), 30.minutes(), 2.hours()])]
impl SendGuestEmail {
    async fn handle(self) -> laravel::Result<()> {
        let company = Tenant::Company(self.company_id);
        let id = self.guest_email_id;
        let Some((recipient, email)) = tenancy::within(company, async || guest_emails::prepare(id).await).await? else {
            return Ok(());
        };

        // Outside the transaction, so a slow email service doesn't keep the database waiting...
        email_accounts::send(self.company_id, recipient, email).await?;

        tenancy::within(company, async || guest_emails::mark(id, GuestEmailStatus::Sent).await).await
    }

    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        tenancy::within(Tenant::Company(self.company_id), async || {
            guest_emails::mark(self.guest_email_id, GuestEmailStatus::Failed).await
        })
        .await
    }
}
