use laravel::inertia;
use laravel::prelude::*;

use crate::actions::gift_vouchers;
use crate::models::{GiftVoucher, User};

pub async fn store(Authenticated(actor): Authenticated<User>, gift_voucher: GiftVoucher) -> laravel::Result<Redirect> {
    gift_vouchers::accept(&actor, gift_voucher.id).await?;
    inertia::flash("toast", "Accepted. The buyer gets the voucher by email.")?;

    Ok(Redirect::back())
}
