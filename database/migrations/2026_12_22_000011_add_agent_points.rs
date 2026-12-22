use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE bookings
         ADD COLUMN agent_points bigint,
         ADD CONSTRAINT bookings_agent_points_check CHECK (agent_points >= 0)",
    )
    .statement()
    .await?;

    Ok(())
}
