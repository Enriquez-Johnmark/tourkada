use laravel::queue::{Queueable, job};

use crate::actions::demonstrations;

/// Delete old requests for a demonstration, as their form promises. Safe to run any number of times.
#[derive(Queueable)]
pub struct ForgetOldDemonstrations;

#[job]
impl ForgetOldDemonstrations {
    async fn handle(self) -> laravel::Result<()> {
        demonstrations::forget_old().await
    }
}
