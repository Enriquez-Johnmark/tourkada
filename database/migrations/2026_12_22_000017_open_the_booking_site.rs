use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            table.boolean("takes_online_bookings").default(false);
        })
        .await?;

    // The terms themselves are kept with every booking. This says that the customer accepted them...
    tx.schema()
        .alter("bookings", |table| {
            table.timestamp("terms_accepted_at").nullable();
        })
        .await
}
