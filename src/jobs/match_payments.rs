use laravel::queue::{Queueable, job};

use crate::actions::payment_matching;

/// Compare the online payments of one company with its provider. Safe to run any number of times.
#[derive(Queueable)]
pub struct MatchPayments {
    pub company_id: u64,
}

#[job(timeout = 5.minutes())]
impl MatchPayments {
    async fn handle(self) -> laravel::Result<()> {
        payment_matching::run(self.company_id).await
    }
}
