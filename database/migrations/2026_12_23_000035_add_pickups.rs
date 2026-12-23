use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        // Where a package picks guests up, and how long before the trip leaves...
        "ALTER TABLE tour_packages ADD COLUMN pickup_places jsonb NOT NULL DEFAULT '[]'",
        // ...and the name of the place where the guests of a booking wait.
        "ALTER TABLE bookings ADD COLUMN pickup_place text",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
