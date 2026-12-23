use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE tour_packages
            ADD COLUMN good_for jsonb NOT NULL DEFAULT '[]',
            ADD COLUMN not_for jsonb NOT NULL DEFAULT '[]'",
    )
    .statement()
    .await?;

    Ok(())
}
