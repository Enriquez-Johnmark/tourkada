use laravel::prelude::*;
use laravel::storage;

use crate::models::GiftVoucher;
use crate::pictures;

/// The buyer's picture of the receipt. The page never tells the name of its file.
pub async fn show(gift_voucher: GiftVoucher) -> laravel::Result<Response> {
    let file = gift_voucher
        .proof
        .as_ref()
        .and_then(|proof| proof.files().pop())
        .or_abort(404)?;

    Ok(storage::response(&pictures::path(&file).await?)?
        .into_response()
        .with_header("cache-control", "private, no-store"))
}
