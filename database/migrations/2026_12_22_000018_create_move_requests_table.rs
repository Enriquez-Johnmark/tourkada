use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("move_requests", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.big_integer("departure_id");
            // The prices the customer saw, so an answer that takes a day never costs them more...
            table.jsonb("rates");
            table.date("asked_on");
            table.string("note").length(500).nullable();
            table
                .enumeration("status", ["pending", "approved", "refused", "withdrawn"])
                .default("pending");
            table.string("refusal_reason").length(500).nullable();
            table.big_integer("decided_by").nullable();
            table.timestamp("decided_at").nullable();
            table.timestamps();

            table.index(["company_id", "booking_id"]);
            table.index(["company_id", "departure_id"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tx.schema()
        .alter("bookings", |table| {
            // A later cancellation never costs less than it did on the day the customer asked to move (BR-2f)...
            table.integer("days_left_when_moved").nullable();
        })
        .await?;

    for statement in [
        "ALTER TABLE move_requests
         ADD CONSTRAINT move_requests_decided_check CHECK ((status = 'pending') = (decided_at IS NULL)),
         ADD CONSTRAINT move_requests_company_id_decided_by_foreign
             FOREIGN KEY (company_id, decided_by) REFERENCES users (company_id, id) ON DELETE SET NULL (decided_by)",
        "CREATE UNIQUE INDEX move_requests_one_pending_unique ON move_requests (booking_id) WHERE status = 'pending'",
        "SELECT isolate_by_company('move_requests')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
