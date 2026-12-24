use laravel::prelude::*;

use crate::actions::gift_vouchers;
use crate::http::handlers::vouchers;
use crate::models::PortalPolicy;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct VoucherLookupForm {
    #[validate(max_length(255))]
    search: Option<String>,
}

/// Find a voucher by its code, or go on with a name or a number. A code pays, so it never becomes part of an address.
pub async fn store(Valid(form): Valid<VoucherLookupForm>) -> laravel::Result<Redirect> {
    let search = form.search.unwrap_or_default();

    if let Some(voucher) = gift_vouchers::with_code(&search).await? {
        return Ok(redirect!(vouchers::show, &voucher));
    }

    Ok(redirect!(vouchers::index).with_query([("search", search)]))
}
