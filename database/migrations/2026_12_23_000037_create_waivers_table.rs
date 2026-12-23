use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("waivers", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.big_integer("guest_id");
            // Empty once the guest's details are deleted...
            table.string("signed_by").nullable();
            table.text("body");
            table.timestamp("signed_at");
            table.timestamps();

            table.unique(["company_id", "guest_id"]);
            table.index(["company_id", "booking_id"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE guests ADD CONSTRAINT guests_company_id_id_unique UNIQUE (company_id, id)",
        "ALTER TABLE waivers ADD CONSTRAINT waivers_guest_foreign FOREIGN KEY (company_id, guest_id)
             REFERENCES guests (company_id, id) ON DELETE CASCADE",
        "SELECT isolate_by_company('waivers')",
        // The words every guest signs, and the packages that need it...
        "ALTER TABLE companies ADD COLUMN waiver text",
        "ALTER TABLE tour_packages ADD COLUMN needs_waiver boolean NOT NULL DEFAULT false",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
