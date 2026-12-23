use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("bookings", |table| {
            // The company's own number for a booking it made before Tourkada. Unique, so a file read in twice sells
            // no seat twice...
            table.string("old_reference").length(50).nullable();

            table.unique(["company_id", "old_reference"]);
        })
        .await?;

    for sql in [
        "ALTER TABLE bookings DROP CONSTRAINT bookings_source_check",
        "ALTER TABLE bookings ADD CONSTRAINT bookings_source_check CHECK (source IN \
         ('walk_in', 'phone', 'social_media', 'email', 'website', 'agent', 'imported'))",
    ] {
        tx.query(sql).statement().await?;
    }

    Ok(())
}
