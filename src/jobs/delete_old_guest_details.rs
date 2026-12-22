use laravel::queue::{Queueable, job};
use laravel::time::ToSpan;

use crate::actions::guest_details;
use crate::models::Company;
use crate::philippine_time;
use crate::tenancy::{self, Tenant};

/// Remove old guest details at every company that chose how long to keep them, closed ones too. Safe to run any number
/// of times.
#[derive(Queueable)]
pub struct DeleteOldGuestDetails;

#[job]
impl DeleteOldGuestDetails {
    async fn handle(self) -> laravel::Result<()> {
        let companies = tenancy::within(Tenant::Platform, async || {
            Company::query()
                .filter(Company::guest_details_months.is_not_null())
                .order_by(Company::id.asc())
                .get()
                .await
        })
        .await?;

        for company in companies {
            let Some(months) = company.guest_details_months else {
                continue;
            };
            let day = philippine_time::today()? - months.months();
            let deleted = tenancy::within(Tenant::Company(company.id), async || {
                guest_details::delete_before(day).await
            })
            .await;

            // One company's problem must not keep the details of the others...
            if let Err(error) = deleted {
                laravel::report(error.context(format!("old guest details of company {}", company.id)));
            }
        }

        Ok(())
    }
}
