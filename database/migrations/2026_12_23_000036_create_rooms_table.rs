use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rooms", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("departure_id");
            table.string("name");
            table.integer("sleeps");
            table.timestamps();

            table.unique(["departure_id", "name"]);
            // Lets a guest refer to a room together with its company...
            table.unique(["company_id", "id"]);
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE rooms ADD CONSTRAINT rooms_sleeps_check CHECK (sleeps > 0)",
        "SELECT isolate_by_company('rooms')",
        // Only the room is forgotten when it goes, never the guest's company...
        "ALTER TABLE guests ADD COLUMN room_id bigint,
             ADD CONSTRAINT guests_room_foreign FOREIGN KEY (company_id, room_id)
                 REFERENCES rooms (company_id, id) ON DELETE SET NULL (room_id)",
        "CREATE INDEX guests_room_index ON guests (company_id, room_id) WHERE room_id IS NOT NULL",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
