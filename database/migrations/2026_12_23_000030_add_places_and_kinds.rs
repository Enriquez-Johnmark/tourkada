use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tour_packages", |table| {
            table.string("place").length(60).nullable();
        })
        .await?;
    tx.query("ALTER TABLE tour_packages ADD COLUMN kinds jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;

    Ok(())
}
