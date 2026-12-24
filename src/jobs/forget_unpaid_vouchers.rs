use laravel::queue::{Queueable, job};

use crate::actions::gift_vouchers;
use crate::tenancy::{self, Tenant};

/// Forget the gift vouchers that were ordered and never paid. Safe to run any number of times.
#[derive(Queueable)]
pub struct ForgetUnpaidVouchers;

#[job]
impl ForgetUnpaidVouchers {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            tenancy::within(Tenant::Company(id), async || gift_vouchers::forget_unpaid().await).await
        })
        .await
    }
}
