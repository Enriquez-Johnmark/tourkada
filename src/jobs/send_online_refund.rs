use laravel::queue::{Queueable, job};

use crate::actions::online_refunds;

/// Ask a provider to give money back. `online_refunds::send` does it once, however often this runs.
#[derive(Queueable)]
pub struct SendOnlineRefund {
    pub company_id: u64,
    pub online_refund_id: u64,
}

#[job]
impl SendOnlineRefund {
    async fn handle(self) -> laravel::Result<()> {
        online_refunds::send(self.company_id, self.online_refund_id).await
    }
}
