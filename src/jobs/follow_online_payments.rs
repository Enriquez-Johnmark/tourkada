use laravel::queue::{Queueable, job};

use crate::actions::{online_payments, online_refunds};
use crate::tenancy::{self, Tenant};

/// Ask the providers about every payment and refund without an answer. Safe to run any number of times.
#[derive(Queueable)]
pub struct FollowOnlinePayments;

#[job]
impl FollowOnlinePayments {
    async fn handle(self) -> laravel::Result<()> {
        tenancy::for_each_open_company(async |id| {
            let company = Tenant::Company(id);

            // Each on its own, so a provider that fails never undoes what another payment did...
            for page in tenancy::within(company, online_payments::waiting).await? {
                if let Err(error) = tenancy::within(company, async || online_payments::follow(page).await).await {
                    laravel::report(error.context(format!("online payment {page} of company {id}")));
                }
            }

            for refund in tenancy::within(company, online_refunds::waiting).await? {
                if let Err(error) = online_refunds::follow(id, refund).await {
                    laravel::report(error.context(format!("online refund {refund} of company {id}")));
                }
            }

            tenancy::within(company, online_payments::forget_keys).await
        })
        .await
    }
}
