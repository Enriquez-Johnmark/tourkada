use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("conversations", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("reference").length(20);
            table.string("name").length(150);
            table.string("email");
            table.string("subject").length(150);
            // As the customer typed it, so it may name no booking...
            table.string("booking_reference").length(20).nullable();
            table.enumeration("status", ["open", "resolved"]).default("open");
            // The customer wrote last, so someone has to answer...
            table.boolean("is_waiting").default(true);
            table.big_integer("assigned_to").nullable();
            table.timestamp("last_message_at");
            table.timestamps();

            table.unique(["company_id", "id"]);
            table.unique(["company_id", "reference"]);
            table.index(["company_id", "status", "last_message_at"]);
        })
        .await?;

    tx.schema()
        .create("conversation_messages", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("conversation_id");
            table.enumeration("kind", ["customer", "answer", "note"]);
            table.text("body");
            table.big_integer("author_id").nullable();
            // Kept for when the account is deleted...
            table.string("author_name").nullable();
            table
                .enumeration("email_status", ["queued", "sent", "failed", "skipped"])
                .nullable();
            table.timestamps();

            table.index(["company_id", "conversation_id"]);
            table
                .foreign(["company_id", "conversation_id"])
                .references("conversations", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE conversations
         ADD CONSTRAINT conversations_waiting_check CHECK (status = 'open' OR NOT is_waiting),
         ADD CONSTRAINT conversations_company_id_assigned_to_foreign
             FOREIGN KEY (company_id, assigned_to) REFERENCES users (company_id, id) ON DELETE SET NULL (assigned_to)",
        // Only an answer is emailed, so a note can never reach the customer by mistake...
        "ALTER TABLE conversation_messages
         ADD CONSTRAINT conversation_messages_email_check CHECK ((kind = 'answer') = (email_status IS NOT NULL)),
         ADD CONSTRAINT conversation_messages_company_id_author_id_foreign
             FOREIGN KEY (company_id, author_id) REFERENCES users (company_id, id) ON DELETE SET NULL (author_id)",
        "SELECT isolate_by_company('conversations')",
        "SELECT isolate_by_company('conversation_messages')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
