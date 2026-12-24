use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // What each guest pays to a government or a port, in the price or on the day...
    tx.query("ALTER TABLE tour_packages ADD COLUMN local_fees jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;

    Ok(())
}
