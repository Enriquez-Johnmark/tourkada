use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // As the company's BIR certificate has them...
            table.string("tax_name").length(200).nullable();
            table.string("tax_number").length(30).nullable();
            table.string("tax_address").length(500).nullable();
            table.boolean("is_vat_registered").nullable();
            table.json("bir_certificate").nullable();
            table.boolean("gives_receipts").default(false);
            // The first trips whose invoices count...
            table.date("invoices_since").nullable();
        })
        .await?;
    tx.schema()
        .alter("bookings", |table| {
            // Whose name goes on the invoice. All three are encrypted...
            table.text("invoice_name").nullable();
            table.text("invoice_address").nullable();
            table.text("invoice_tax_number").nullable();
            table.timestamp("invoice_asked_at").nullable();
            table.string("no_invoice_reason").length(300).nullable();
        })
        .await?;
    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.string("number").length(40);
            // The number however someone types it...
            table.string("number_key").length(40);
            table.date("issued_on");
            table.big_integer("amount_centavos");
            table.string("added_by");
            table.timestamps();

            // The last guard against one invoice for two bookings...
            table.unique(["company_id", "number_key"]);
            table.index(["company_id", "booking_id"]);
            table.index(["company_id", "issued_on"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"]);
        })
        .await?;

    for statement in [
        "SELECT isolate_by_company('invoices')",
        "ALTER TABLE invoices ADD CONSTRAINT invoices_amount_check CHECK (amount_centavos > 0)",
        "ALTER TABLE companies ADD CONSTRAINT companies_tax_details_check CHECK (
             (NOT gives_receipts AND invoices_since IS NULL) OR
             (tax_name IS NOT NULL AND tax_number IS NOT NULL AND tax_address IS NOT NULL AND is_vat_registered IS NOT NULL)
         )",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
