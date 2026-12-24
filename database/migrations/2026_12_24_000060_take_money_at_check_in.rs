use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        // A phone makes the key, so money that it sends twice counts once...
        "ALTER TABLE payments ADD COLUMN phone_key varchar(64)",
        "CREATE UNIQUE INDEX payments_phone_once ON payments (company_id, phone_key)",
        "ALTER TABLE bookings ADD COLUMN balance_exception_reason text",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
