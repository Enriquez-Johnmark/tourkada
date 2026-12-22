use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The starting fees of decision D-021. Bookings that exist were sold with them...
    for change in [
        "ALTER TABLE companies ADD COLUMN cancellation_fees jsonb NOT NULL DEFAULT
         '[{\"days_before\": 14, \"percent\": 0}, {\"days_before\": 7, \"percent\": 50},
           {\"days_before\": 3, \"percent\": 75}, {\"days_before\": 0, \"percent\": 100}]'",
        "ALTER TABLE bookings ADD COLUMN cancellation_fees jsonb NOT NULL DEFAULT
         '[{\"days_before\": 14, \"percent\": 0}, {\"days_before\": 7, \"percent\": 50},
           {\"days_before\": 3, \"percent\": 75}, {\"days_before\": 0, \"percent\": 100}]'",
        "ALTER TABLE bookings
         ADD COLUMN non_refundable_centavos bigint NOT NULL DEFAULT 0 CHECK (non_refundable_centavos >= 0)",
        // ...while a new booking must say what it was sold with.
        "ALTER TABLE bookings
         ALTER COLUMN cancellation_fees DROP DEFAULT,
         ALTER COLUMN non_refundable_centavos DROP DEFAULT",
        // Null means the company's fees...
        "ALTER TABLE tour_packages ADD COLUMN cancellation_fees jsonb",
        "ALTER TABLE guests
         ADD COLUMN cancellation_asked_on date,
         ADD COLUMN cancellation_fee_centavos bigint,
         ADD CONSTRAINT guests_cancellation_fee_check
             CHECK (cancellation_fee_centavos IS NULL
                 OR (cancelled_at IS NOT NULL AND cancellation_fee_centavos BETWEEN 0 AND price_centavos))",
    ] {
        tx.query(change).statement().await?;
    }

    Ok(())
}
