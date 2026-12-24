use laravel::inertia;
use laravel::prelude::*;

use crate::actions::gift_vouchers;
use crate::models::{GiftVoucher, User};

/// Send the voucher to its buyer again.
pub async fn store(Authenticated(actor): Authenticated<User>, gift_voucher: GiftVoucher) -> laravel::Result<Redirect> {
    gift_vouchers::send_again(&actor, gift_voucher.id).await?;
    inertia::flash("toast", "Sent again.")?;

    Ok(Redirect::back())
}
