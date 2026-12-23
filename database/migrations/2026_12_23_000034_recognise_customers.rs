use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        // Who this is, for finding their other bookings. It empties by itself when their details are deleted...
        "ALTER TABLE guests ADD COLUMN person text GENERATED ALWAYS AS (
             coalesce(lower(email), nullif(regexp_replace(contact_number, '[^0-9]', '', 'g'), ''))
         ) STORED",
        "CREATE INDEX guests_person_index ON guests (company_id, person, id) WHERE is_lead",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
