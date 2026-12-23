use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // What a package offers...
    tx.query("ALTER TABLE tour_packages ADD COLUMN extras jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;
    // ...and what each guest chose, at the price of that day.
    tx.query("ALTER TABLE guests ADD COLUMN extras jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;
    // A fee counts them too, so it can be higher than the price of the seat...
    for sql in [
        "ALTER TABLE guests DROP CONSTRAINT guests_cancellation_fee_check",
        "ALTER TABLE guests ADD CONSTRAINT guests_cancellation_fee_check \
         CHECK (cancellation_fee_centavos IS NULL OR (cancelled_at IS NOT NULL AND cancellation_fee_centavos >= 0))",
    ] {
        tx.query(sql).statement().await?;
    }

    Ok(())
}
