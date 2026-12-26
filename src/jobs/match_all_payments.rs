use laravel::queue::{Queueable, job};

use crate::actions::payment_matching;
use crate::jobs::MatchPayments;
use crate::tenancy::{self, Tenant};

/// Start the daily check of each company that takes online payments. Each has its own, so a slow provider keeps nobody
/// else waiting.
#[derive(Queueable)]
pub struct MatchAllPayments;

#[job]
impl MatchAllPayments {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |company_id| {
            tenancy::within(Tenant::Company(company_id), async || {
                if payment_matching::is_needed().await? {
                    MatchPayments { company_id }.dispatch().await?;
                }

                Ok(())
            })
            .await
        })
        .await
    }
}
