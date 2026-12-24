use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::gift_vouchers;
use crate::models::{GiftVoucher, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct VoucherReturnForm {
    #[validate(required, max_length(60), label = "way")]
    way: String,
    #[validate(required, label = "day")]
    returned_on: Date,
}

/// Write down that the buyer has the money back. Tourkada sends none itself.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    gift_voucher: GiftVoucher,
    Valid(form): Valid<VoucherReturnForm>,
) -> laravel::Result<Redirect> {
    gift_vouchers::give_money_back(&actor, gift_voucher.id, &form.way, form.returned_on).await?;
    inertia::flash("toast", "Written down. The voucher doesn't work any more.")?;

    Ok(Redirect::back())
}
