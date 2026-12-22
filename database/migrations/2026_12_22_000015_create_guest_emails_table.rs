use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("guest_emails", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.string("kind").length(30);
            table.string("subject");
            table.text("message");
            table.string("recipient");
            table
                .enumeration("status", ["queued", "sent", "failed", "skipped"])
                .default("queued");
            // Something that must be sent only once, such as the reminder for one trip...
            table.string("once_key").length(60).nullable();
            table.big_integer("created_by").nullable();
            table.timestamp("sent_at").nullable();
            table.timestamps();

            table.unique(["company_id", "once_key"]);
            table.index(["company_id", "booking_id"]);
            table.index(["company_id", "status"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE guest_emails
         ADD CONSTRAINT guest_emails_sent_check CHECK ((status = 'sent') = (sent_at IS NOT NULL)),
         ADD CONSTRAINT guest_emails_company_id_created_by_foreign
             FOREIGN KEY (company_id, created_by) REFERENCES users (company_id, id) ON DELETE SET NULL (created_by)",
        "SELECT isolate_by_company('guest_emails')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
