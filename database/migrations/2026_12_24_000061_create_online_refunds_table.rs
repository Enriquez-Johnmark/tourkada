use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Money that goes back through the provider it came from. It becomes a refund once the provider says it is gone...
    tx.schema()
        .create("online_refunds", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("payment_account_id");
            table.big_integer("booking_id");
            table.big_integer("payment_id");
            table.string("reference");
            table.string("provider_reference").nullable();
            table.big_integer("amount_centavos");
            table.string("status");
            table.text("problem").nullable();
            table.string("asked_by");
            table.timestamp("sent_at").nullable();
            table.timestamps();

            table.unique(["company_id", "reference"]);
            table.index(["company_id", "booking_id"]);
            table
                .foreign(["company_id", "payment_account_id"])
                .references("payment_accounts", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "SELECT isolate_by_company('online_refunds')",
        "ALTER TABLE online_refunds ADD CONSTRAINT online_refunds_amount_check CHECK (amount_centavos > 0)",
        "ALTER TABLE payments ADD CONSTRAINT payments_company_id_id_unique UNIQUE (company_id, id)",
        "ALTER TABLE online_refunds ADD CONSTRAINT online_refunds_payment_foreign
             FOREIGN KEY (company_id, payment_id) REFERENCES payments (company_id, id) ON DELETE CASCADE",
        // One at a time for a payment, so two clicks never send the money twice...
        "CREATE UNIQUE INDEX online_refunds_one_open ON online_refunds (company_id, payment_id)
             WHERE status IN ('asked', 'sent')",
        "REVOKE DELETE ON online_refunds FROM tourkada_app",
        // The account that took the money can give it back...
        "ALTER TABLE payments
             ADD COLUMN payment_account_id bigint,
             ADD CONSTRAINT payments_account_foreign
                 FOREIGN KEY (company_id, payment_account_id) REFERENCES payment_accounts (company_id, id)",
        "ALTER TABLE companies ADD COLUMN refund_limit_centavos bigint CHECK (refund_limit_centavos >= 0)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
