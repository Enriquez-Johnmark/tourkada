use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cancellation_requests", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            // Null for the whole booking, even if someone adds a guest later...
            table.jsonb("guest_ids").nullable();
            table.big_integer("requested_by").nullable();
            table.date("asked_on");
            table.string("reason").length(500);
            table
                .enumeration("status", ["pending", "accepted", "dismissed", "withdrawn"])
                .default("pending");
            table.string("dismissal_reason").length(500).nullable();
            table.big_integer("decided_by").nullable();
            table.timestamp("decided_at").nullable();
            table.timestamps();

            table.index(["company_id", "booking_id"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE cancellation_requests
         ADD CONSTRAINT cancellation_requests_decided_check CHECK ((status = 'pending') = (decided_at IS NULL)),
         ADD CONSTRAINT cancellation_requests_company_id_requested_by_foreign
             FOREIGN KEY (company_id, requested_by) REFERENCES users (company_id, id) ON DELETE SET NULL (requested_by),
         ADD CONSTRAINT cancellation_requests_company_id_decided_by_foreign
             FOREIGN KEY (company_id, decided_by) REFERENCES users (company_id, id) ON DELETE SET NULL (decided_by)",
        "CREATE UNIQUE INDEX cancellation_requests_one_pending_unique
         ON cancellation_requests (booking_id) WHERE status = 'pending'",
        "SELECT isolate_by_company('cancellation_requests')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
