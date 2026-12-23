use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE departures ADD COLUMN costs jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;

    Ok(())
}
