use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        // When someone last changed whether they arrived, so an older mark from a phone without a signal can't undo it...
        "ALTER TABLE guests ADD COLUMN marked_at timestamp(6)",
        "UPDATE guests SET marked_at = coalesce(arrived_at, no_show_at)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
