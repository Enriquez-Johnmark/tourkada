use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("bookings", |table| {
            // Both are encrypted, because people write about their health...
            table.text("guest_request").nullable();
            table.text("office_note").nullable();
        })
        .await
}
