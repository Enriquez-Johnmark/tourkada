use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Lets an assignment refer to both records together with their company, so they can never belong to two...
    for statement in [
        "ALTER TABLE users ADD CONSTRAINT users_company_id_id_unique UNIQUE (company_id, id)",
        "ALTER TABLE departures ADD CONSTRAINT departures_company_id_id_unique UNIQUE (company_id, id)",
    ] {
        tx.query(statement).statement().await?;
    }

    tx.schema()
        .create("departure_user", |table| {
            table.big_integer("company_id");
            table.big_integer("departure_id");
            table.big_integer("user_id");

            table.unique(["departure_id", "user_id"]);
            table.index(["company_id", "user_id"]);
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "user_id"])
                .references("users", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    tx.query("SELECT isolate_by_company('departure_user')")
        .statement()
        .await?;

    Ok(())
}
