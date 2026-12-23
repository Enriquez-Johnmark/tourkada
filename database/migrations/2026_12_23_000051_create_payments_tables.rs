use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // How a guest can pay a company, such as its GCash number or bank account...
    tx.schema()
        .create("payment_ways", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("name");
            table.string("account_name").nullable();
            table.string("account_number").nullable();
            table.text("instructions").nullable();
            table.json("code").nullable();
            table.timestamp("retired_at").nullable();
            table.timestamps();

            table.unique(["company_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("payments", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.string("kind");
            table.string("status");
            table.string("way");
            table.big_integer("amount_centavos");
            table.date("paid_on");
            table.string("reference").nullable();
            // The way and the number, written the same way each time, so one transfer never counts twice...
            table.string("reference_key").nullable();
            table.json("proof").nullable();
            // Empty when the customer added it...
            table.string("added_by").nullable();
            table.string("checked_by").nullable();
            table.timestamp("checked_at").nullable();
            table.text("refusal_reason").nullable();
            table.timestamps();

            table.index(["company_id", "booking_id"]);
            table.index(["company_id", "status"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "SELECT isolate_by_company('payment_ways')",
        "SELECT isolate_by_company('payments')",
        "ALTER TABLE payments ADD CONSTRAINT payments_amount_check CHECK (amount_centavos > 0)",
        "CREATE UNIQUE INDEX payments_accepted_once ON payments (company_id, reference_key)
             WHERE status = 'accepted' AND kind = 'payment'",
        "CREATE UNIQUE INDEX payments_sent_once ON payments (company_id, booking_id, reference_key)
             WHERE status IN ('waiting', 'accepted') AND kind = 'payment'",
        // Money that was counted stays as it is. A mistake is put right with another line...
        "CREATE FUNCTION keep_accepted_payments() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF OLD.status = 'accepted' AND (NEW.status, NEW.kind, NEW.booking_id, NEW.amount_centavos, NEW.paid_on, NEW.way)
                 IS DISTINCT FROM (OLD.status, OLD.kind, OLD.booking_id, OLD.amount_centavos, OLD.paid_on, OLD.way) THEN
                 RAISE EXCEPTION 'An accepted payment can''t change.';
             END IF;
             RETURN NEW;
         END $$",
        "CREATE TRIGGER keep_accepted_payments BEFORE UPDATE ON payments
             FOR EACH ROW EXECUTE FUNCTION keep_accepted_payments()",
        "REVOKE DELETE ON payments FROM tourkada_app",
        "ALTER TABLE companies ADD COLUMN balance_due_days integer NOT NULL DEFAULT 0
             CHECK (balance_due_days BETWEEN 0 AND 365)",
        // What a booking was sold with. Older ones were never asked for a downpayment...
        "ALTER TABLE bookings
             ADD COLUMN downpayment_percent integer CHECK (downpayment_percent BETWEEN 1 AND 100),
             ADD COLUMN downpayment_centavos bigint CHECK (downpayment_centavos > 0),
             ADD COLUMN balance_due_days integer NOT NULL DEFAULT 0 CHECK (balance_due_days BETWEEN 0 AND 365)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
