use laravel::inertia;
use laravel::prelude::*;

use crate::actions::gift_vouchers;
use crate::http::handlers::payment_refusals::RefusalForm;
use crate::models::{GiftVoucher, User};

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    gift_voucher: GiftVoucher,
    Valid(form): Valid<RefusalForm>,
) -> laravel::Result<Redirect> {
    gift_vouchers::refuse(&actor, gift_voucher.id, &form.reason).await?;
    inertia::flash("toast", "Refused. The buyer can send it again.")?;

    Ok(Redirect::back())
}
