use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vehicles", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("name");
            table.string("kind");
            table.integer("seats");
            table.timestamp("retired_at").nullable();
            table.timestamps();

            table.unique(["company_id", "name"]);
            // Lets a departure refer to a vehicle together with its company...
            table.unique(["company_id", "id"]);
        })
        .await?;
    tx.schema()
        .create("departure_vehicle", |table| {
            table.big_integer("company_id");
            table.big_integer("departure_id");
            table.big_integer("vehicle_id");

            table.unique(["departure_id", "vehicle_id"]);
            table.index(["company_id", "vehicle_id"]);
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "vehicle_id"])
                .references("vehicles", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE vehicles ADD CONSTRAINT vehicles_seats_check CHECK (seats > 0)",
        "SELECT isolate_by_company('vehicles')",
        "SELECT isolate_by_company('departure_vehicle')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
