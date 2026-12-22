use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("affiliate_codes", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("agent_id");
            table.string("code").length(20);
            // Null for a code that only records who sent the customer...
            table.jsonb("discount").nullable();
            table.date("starts_on").nullable();
            table.date("ends_on").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();

            table.unique(["company_id", "id"]);
            table.unique(["company_id", "code"]);
            table.index(["company_id", "agent_id"]);
            table
                .foreign(["company_id", "agent_id"])
                .references("users", ["company_id", "id"])
                .restrict_on_delete();
            table.check("affiliate_codes_days_check", col("ends_on").ge(col("starts_on")));
        })
        .await?;

    tx.schema()
        .create("discount_requests", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.big_integer("agent_id");
            table.jsonb("discount");
            table.string("reason").length(500);
            table
                .enumeration("status", ["pending", "approved", "refused"])
                .default("pending");
            table.string("refusal_reason").length(500).nullable();
            table.big_integer("decided_by").nullable();
            table.timestamp("decided_at").nullable();
            table.timestamps();

            table.index(["company_id", "booking_id"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "agent_id"])
                .references("users", ["company_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE discount_requests
         ADD CONSTRAINT discount_requests_decided_check CHECK ((status = 'pending') = (decided_at IS NULL)),
         ADD CONSTRAINT discount_requests_company_id_decided_by_foreign
             FOREIGN KEY (company_id, decided_by) REFERENCES users (company_id, id) ON DELETE SET NULL (decided_by)",
        "CREATE UNIQUE INDEX discount_requests_one_pending_unique
         ON discount_requests (booking_id) WHERE status = 'pending'",
        "SELECT isolate_by_company('affiliate_codes')",
        "SELECT isolate_by_company('discount_requests')",
        // The booking keeps the discounts it was given, so a later change to the code never touches it...
        "ALTER TABLE bookings
         ADD COLUMN affiliate_code_id bigint,
         ADD COLUMN code_discount jsonb,
         ADD COLUMN approved_discount jsonb,
         ADD CONSTRAINT bookings_company_id_affiliate_code_id_foreign
             FOREIGN KEY (company_id, affiliate_code_id) REFERENCES affiliate_codes (company_id, id)",
        "CREATE INDEX bookings_company_id_affiliate_code_id_index ON bookings (company_id, affiliate_code_id)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
