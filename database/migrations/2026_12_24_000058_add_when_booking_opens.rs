use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tour_packages", |table| {
            // Empty means that guests can book as soon as a date is on sale...
            table.integer("booking_opens_days").nullable();
        })
        .await
}
