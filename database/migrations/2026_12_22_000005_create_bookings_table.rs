use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bookings", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("departure_id");
            // Shown to customers, so it is random and says nothing about how many bookings there are...
            table.string("reference").length(8);
            table.enumeration("source", ["walk_in", "phone", "social_media", "email", "website", "agent"]);
            table.string("emergency_contact_name").length(150).nullable();
            table.string("emergency_contact_number").length(40).nullable();
            // What the booking was sold with, so a later change to the package or the terms never touches it...
            table.jsonb("rates");
            table.text("booking_terms").nullable();
            table.text("cancellation_policy").nullable();
            table.string("over_capacity_reason").length(500).nullable();
            table.big_integer("created_by").nullable();
            table.timestamps();

            table.unique(["company_id", "id"]);
            table.unique(["company_id", "reference"]);
            table.index(["company_id", "departure_id"]);
            table
                .foreign(["company_id", "departure_id"])
                .references("departures", ["company_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tx.query(
        "ALTER TABLE bookings
         ADD CONSTRAINT bookings_company_id_created_by_foreign
         FOREIGN KEY (company_id, created_by) REFERENCES users (company_id, id) ON DELETE SET NULL (created_by)",
    )
    .statement()
    .await?;

    tx.query("SELECT isolate_by_company('bookings')").statement().await?;

    tx.schema()
        .create("guests", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.boolean("is_lead").default(false);
            table.string("first_name").length(100).nullable();
            table.string("last_name").length(100).nullable();
            table.date("birthday").nullable();
            table.string("address").length(500).nullable();
            table.char("nationality").length(2).nullable();
            table.string("email").nullable();
            table.string("contact_number").length(40).nullable();
            table.string("whatsapp_number").length(40).nullable();
            table.string("rate_name").length(60).nullable();
            table.big_integer("price_centavos");
            table.timestamp("held_until").nullable();
            table.timestamp("confirmed_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.string("cancellation_reason").length(500).nullable();
            table.timestamps();

            table.index(["company_id", "booking_id"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
            table.check("guests_price_centavos_check", col("price_centavos").ge(0));
        })
        .await?;

    for statement in [
        "ALTER TABLE guests
         ADD CONSTRAINT guests_seat_check CHECK (confirmed_at IS NOT NULL OR held_until IS NOT NULL),
         ADD CONSTRAINT guests_cancellation_check CHECK ((cancelled_at IS NULL) = (cancellation_reason IS NULL))",
        "CREATE UNIQUE INDEX guests_one_lead_unique ON guests (booking_id) WHERE is_lead",
        "SELECT isolate_by_company('guests')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
