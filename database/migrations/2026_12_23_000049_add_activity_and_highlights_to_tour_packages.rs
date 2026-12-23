use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tour_packages", |table| {
            table.string("activity_level").length(20).nullable();
        })
        .await?;
    tx.query("ALTER TABLE tour_packages ADD COLUMN highlights jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;

    Ok(())
}
