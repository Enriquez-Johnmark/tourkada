use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // What the provider has for a page to pay on, the last time we asked. Empty means that we never heard...
    for statement in [
        "ALTER TABLE online_payments
             ADD CONSTRAINT online_payments_company_id_id_unique UNIQUE (company_id, id),
             ADD COLUMN payment_number varchar(255),
             ADD COLUMN seen_at timestamp(6),
             ADD COLUMN seen_centavos bigint,
             ADD COLUMN returned_centavos bigint NOT NULL DEFAULT 0,
             ADD COLUMN returned_on date,
             ADD COLUMN is_return_unclear boolean NOT NULL DEFAULT false,
             ADD COLUMN left_centavos bigint NOT NULL DEFAULT 0,
             ADD COLUMN left_reason text,
             ADD COLUMN left_by varchar(255)",
        "ALTER TABLE payment_accounts
             ADD COLUMN match_asked_at timestamp(6),
             ADD COLUMN matched_at timestamp(6),
             ADD COLUMN match_problem text,
             ADD COLUMN hides_disputes boolean NOT NULL DEFAULT false",
    ] {
        tx.query(statement).statement().await?;
    }

    // Guests whose bank asks for a card payment back, as the provider tells it...
    tx.schema()
        .create("payment_disputes", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("payment_account_id");
            table.big_integer("online_payment_id");
            table.string("reference");
            table.big_integer("amount_centavos");
            table.string("reason").nullable();
            table.string("status");
            table.timestamp("opened_at");
            table.timestamp("answer_by").nullable();
            table.timestamp("warned_at").nullable();
            table.timestamps();

            table.unique(["company_id", "payment_account_id", "reference"]);
            table.index(["company_id", "online_payment_id"]);
            table
                .foreign(["company_id", "payment_account_id"])
                .references("payment_accounts", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "online_payment_id"])
                .references("online_payments", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "SELECT isolate_by_company('payment_disputes')",
        "ALTER TABLE payment_disputes ADD CONSTRAINT payment_disputes_amount_check CHECK (amount_centavos > 0)",
        "REVOKE DELETE ON payment_disputes FROM tourkada_app",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
