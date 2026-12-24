use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tour_packages", |table| {
            table.text("after_trip_message").nullable();
        })
        .await
}
