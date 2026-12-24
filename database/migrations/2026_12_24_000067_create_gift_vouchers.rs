use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // Off until an Admin turns it on, because the company owes a trip for each one...
            table.boolean("sells_gift_vouchers").default(false);
        })
        .await?;
    tx.schema()
        .create("gift_vouchers", |table| {
            table.id();
            table.big_integer("company_id");
            // What names it, for a transfer or on the phone. It pays for nothing...
            table.string("reference").length(20);
            // What pays. Whoever has it can use it...
            table.string("code").length(20);
            table.string("status");
            table.big_integer("amount_centavos");
            table.big_integer("used_centavos").default(0);
            table.string("for_name").length(80).nullable();
            table.string("message").length(300).nullable();
            table.string("buyer_name").length(150).nullable();
            table.string("buyer_email").nullable();
            // The one payment for it...
            table.string("way").nullable();
            table.date("paid_on").nullable();
            table.string("payment_number").nullable();
            table.string("reference_key").nullable();
            table.json("proof").nullable();
            table.string("added_by").nullable();
            table.string("checked_by").nullable();
            table.timestamp("checked_at").nullable();
            table.text("refusal_reason").nullable();
            // The buyer's money back...
            table.string("returned_way").nullable();
            table.date("returned_on").nullable();
            table.string("returned_by").nullable();
            table.timestamps();

            table.unique(["company_id", "reference"]);
            table.unique(["company_id", "code"]);
            // Lets a payment refer to a voucher together with its company...
            table.unique(["company_id", "id"]);
            table.index(["company_id", "status"]);
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            // The voucher that this money came from, or went back to...
            table.big_integer("gift_voucher_id").nullable();
            table.index(["company_id", "gift_voucher_id"]);
            table
                .foreign(["company_id", "gift_voucher_id"])
                .references("gift_vouchers", ["company_id", "id"]);
        })
        .await?;
    tx.schema()
        .alter("online_payments", |table| {
            table.big_integer("gift_voucher_id").nullable();
            table.index(["company_id", "gift_voucher_id"]);
        })
        .await?;

    for statement in [
        "SELECT isolate_by_company('gift_vouchers')",
        // The last guard against paying with the same peso twice...
        "ALTER TABLE gift_vouchers
             ADD CONSTRAINT gift_vouchers_amount_check CHECK (amount_centavos BETWEEN 50000 AND 10000000),
             ADD CONSTRAINT gift_vouchers_used_check CHECK (used_centavos BETWEEN 0 AND amount_centavos),
             ADD CONSTRAINT gift_vouchers_usable_check CHECK (used_centavos = 0 OR status = 'active'),
             ADD CONSTRAINT gift_vouchers_paid_check CHECK (
                 status NOT IN ('active', 'returned') OR (way IS NOT NULL AND paid_on IS NOT NULL)
             )",
        "CREATE UNIQUE INDEX gift_vouchers_paid_once ON gift_vouchers (company_id, reference_key)
             WHERE status IN ('active', 'returned')",
        // An order that nobody paid is forgotten, and the closed pages to pay for it stay...
        "ALTER TABLE online_payments
             ADD FOREIGN KEY (company_id, gift_voucher_id) REFERENCES gift_vouchers (company_id, id)
             ON DELETE SET NULL (gift_voucher_id)",
        "CREATE FUNCTION keep_paid_gift_vouchers() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF OLD.status IN ('active', 'returned') AND (
                 (NEW.amount_centavos, NEW.code, NEW.way, NEW.paid_on)
                     IS DISTINCT FROM (OLD.amount_centavos, OLD.code, OLD.way, OLD.paid_on)
                 OR NEW.status NOT IN ('active', 'returned')
                 OR (OLD.status = 'returned' AND NEW.status <> 'returned')
             ) THEN
                 RAISE EXCEPTION 'A paid gift voucher can''t change.';
             END IF;
             RETURN NEW;
         END $$",
        "CREATE TRIGGER keep_paid_gift_vouchers BEFORE UPDATE ON gift_vouchers
             FOR EACH ROW EXECUTE FUNCTION keep_paid_gift_vouchers()",
        "CREATE OR REPLACE FUNCTION keep_accepted_payments() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF OLD.status = 'accepted' AND (
                 NEW.status, NEW.kind, NEW.booking_id, NEW.amount_centavos, NEW.paid_on, NEW.way, NEW.gift_voucher_id
             ) IS DISTINCT FROM (
                 OLD.status, OLD.kind, OLD.booking_id, OLD.amount_centavos, OLD.paid_on, OLD.way, OLD.gift_voucher_id
             ) THEN
                 RAISE EXCEPTION 'An accepted payment can''t change.';
             END IF;
             RETURN NEW;
         END $$",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
