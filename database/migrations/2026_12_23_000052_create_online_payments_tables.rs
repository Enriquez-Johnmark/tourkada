use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The company's own account at a payment provider. An old one stays until its open payments have an answer...
    tx.schema()
        .create("payment_accounts", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("provider");
            table.boolean("is_test");
            table.text("secret_key").nullable();
            table.text("public_key").nullable();
            table.string("key_ending");
            table.json("methods");
            table.timestamp("tried_at").nullable();
            table.text("problem").nullable();
            table.timestamp("retired_at").nullable();
            table.timestamps();

            table.unique(["company_id", "id"]);
        })
        .await?;

    tx.schema()
        .create("online_payments", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("payment_account_id");
            // Empty when an Admin tries the provider...
            table.big_integer("booking_id").nullable();
            table.string("reference");
            table.string("provider_reference");
            table.text("url");
            table.big_integer("amount_centavos");
            table.string("status");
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
        "SELECT isolate_by_company('payment_accounts')",
        "SELECT isolate_by_company('online_payments')",
        "ALTER TABLE online_payments ADD CONSTRAINT online_payments_amount_check CHECK (amount_centavos > 0)",
        "CREATE UNIQUE INDEX payment_accounts_one_in_use ON payment_accounts (company_id) WHERE retired_at IS NULL",
        "CREATE INDEX online_payments_open ON online_payments (company_id) WHERE status = 'open'",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
