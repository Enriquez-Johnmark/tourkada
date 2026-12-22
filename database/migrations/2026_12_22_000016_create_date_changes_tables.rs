use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("date_changes", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("departure_id");
            // Null when the departure was cancelled, so there is no date to accept...
            table.big_integer("new_departure_id").nullable();
            table.string("reason").length(500);
            table.timestamp("answer_by");
            table
                .enumeration("status", ["open", "finished", "withdrawn"])
                .default("open");
            // When the Managers were told that some guests didn't answer...
            table.timestamp("overdue_alerted_at").nullable();
            table.big_integer("created_by").nullable();
            table.timestamps();

            table.unique(["company_id", "id"]);
            table.index(["company_id", "departure_id"]);
            table.index(["company_id", "new_departure_id"]);
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["company_id", "new_departure_id"])
                .references("departures", ["company_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tx.schema()
        .create("date_change_answers", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("date_change_id");
            table.big_integer("booking_id");
            table
                .enumeration(
                    "answer",
                    ["waiting", "accepted", "other_date", "refund", "cancelled", "no_answer", "withdrawn"],
                )
                .default("waiting");
            table.timestamp("answered_at").nullable();
            // Null when the guest answered by themselves...
            table.big_integer("answered_by").nullable();
            table.timestamps();

            table.unique(["date_change_id", "booking_id"]);
            table.index(["company_id", "booking_id"]);
            table
                .foreign(["company_id", "date_change_id"])
                .references("date_changes", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    tx.schema()
        .alter("departures", |table| {
            // Its guests are being asked to move, so nobody else can book it...
            table.boolean("is_moving").default(false);
            table.timestamp("decision_alerted_at").nullable();
        })
        .await?;

    for statement in [
        "ALTER TABLE date_changes
         ADD CONSTRAINT date_changes_two_departures_check CHECK (departure_id <> new_departure_id),
         ADD CONSTRAINT date_changes_company_id_created_by_foreign
             FOREIGN KEY (company_id, created_by) REFERENCES users (company_id, id) ON DELETE SET NULL (created_by)",
        "CREATE UNIQUE INDEX date_changes_one_open_unique ON date_changes (departure_id) WHERE status = 'open'",
        "ALTER TABLE date_change_answers
         ADD CONSTRAINT date_change_answers_answered_check CHECK ((answer = 'waiting') = (answered_at IS NULL)),
         ADD CONSTRAINT date_change_answers_company_id_answered_by_foreign
             FOREIGN KEY (company_id, answered_by) REFERENCES users (company_id, id) ON DELETE SET NULL (answered_by)",
        "CREATE UNIQUE INDEX date_change_answers_one_waiting_unique
         ON date_change_answers (booking_id) WHERE answer = 'waiting'",
        "SELECT isolate_by_company('date_changes')",
        "SELECT isolate_by_company('date_change_answers')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
