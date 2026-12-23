use laravel::queue::{Queueable, job};

use crate::actions::news;
use crate::tenancy::{self, Tenant};

/// Forget the addresses that were typed for news and never said yes. Safe to run any number of times.
#[derive(Queueable)]
pub struct ForgetUnansweredNews;

#[job]
impl ForgetUnansweredNews {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            tenancy::within(Tenant::Company(id), async || news::forget_unanswered().await).await
        })
        .await
    }
}
