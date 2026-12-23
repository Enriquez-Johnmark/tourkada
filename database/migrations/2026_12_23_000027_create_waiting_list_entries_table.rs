use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("waiting_list_entries", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("departure_id");
            table.string("email");
            table.integer("guests");
            // Their place in the line, which starts again when they ask again...
            table.timestamp("asked_at");
            table.timestamp("told_at").nullable();
            table.timestamps();

            table.unique(["company_id", "departure_id", "email"]);
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE waiting_list_entries
         ADD CONSTRAINT waiting_list_entries_guests_check CHECK (guests > 0),
         ADD CONSTRAINT waiting_list_entries_email_check CHECK (email = lower(email))",
        "SELECT isolate_by_company('waiting_list_entries')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
