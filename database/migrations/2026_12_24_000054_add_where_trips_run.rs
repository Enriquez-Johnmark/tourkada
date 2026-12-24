use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // Empty until the company says it, and then its site works as for one country...
            table.string("trip_reach").nullable();
        })
        .await?;
    tx.schema()
        .alter("tour_packages", |table| {
            // Two letters, such as PH. Every trip so far is in the Philippines...
            table.string("country").default("PH");
        })
        .await
}
