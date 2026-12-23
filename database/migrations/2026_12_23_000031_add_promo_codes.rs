use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // A code without an agent is a promo code of the company itself...
    tx.query("ALTER TABLE affiliate_codes ALTER COLUMN agent_id DROP NOT NULL")
        .statement()
        .await?;
    tx.query(
        "ALTER TABLE affiliate_codes
         ADD COLUMN max_bookings integer,
         ADD CONSTRAINT affiliate_codes_max_bookings_check CHECK (max_bookings > 0)",
    )
    .statement()
    .await?;

    Ok(())
}
