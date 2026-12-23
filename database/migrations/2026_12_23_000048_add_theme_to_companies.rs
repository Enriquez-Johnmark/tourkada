use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // How the booking site looks. Every company starts with the look that it already has...
            table.string("theme").default("island");
        })
        .await
}
