use laravel::queue::{Queueable, job};

use crate::actions::reviews;
use crate::tenancy::{self, Tenant};

/// Ask the guests of every company who came back lately how it was. Safe to run any number of times.
#[derive(Queueable)]
pub struct AskForReviews;

#[job]
impl AskForReviews {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            tenancy::within(Tenant::Company(id), async || reviews::ask().await).await
        })
        .await
    }
}
