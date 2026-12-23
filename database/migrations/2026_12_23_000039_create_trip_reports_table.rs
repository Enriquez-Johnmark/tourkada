use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("trip_reports", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("departure_id");
            table.enumeration("kind", ["incident", "item", "other"]);
            // Encrypted, because an incident can be about someone's health...
            table.text("body");
            table.jsonb("photo").nullable();
            // Kept for when the account is deleted...
            table.string("author_name");
            table.timestamp("resolved_at").nullable();
            table.string("resolved_by").nullable();
            table.timestamps();

            table.index(["company_id", "departure_id"]);
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    tx.query("SELECT isolate_by_company('trip_reports')").statement().await?;

    Ok(())
}
