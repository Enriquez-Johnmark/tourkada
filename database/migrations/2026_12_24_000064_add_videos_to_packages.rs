use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE tour_packages ADD COLUMN videos jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;

    Ok(())
}
