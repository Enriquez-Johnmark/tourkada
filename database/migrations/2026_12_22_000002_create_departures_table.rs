use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Lets departures refer to a package together with its company, so one can never use another company's package...
    tx.query("ALTER TABLE tour_packages ADD CONSTRAINT tour_packages_company_id_id_unique UNIQUE (company_id, id)")
        .statement()
        .await?;

    tx.schema()
        .create("departures", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("tour_package_id");
            table
                .enumeration(
                    "status",
                    ["draft", "scheduled", "confirmed", "completed", "cancelled", "moved"],
                )
                .default("draft");
            // The day and time in the Philippines...
            table.date("departs_on");
            table.string("departure_time").length(5);
            table.integer("min_pax");
            table.integer("capacity");
            table.date("decision_on");
            table.string("cancellation_reason").length(500).nullable();
            table.timestamps();

            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .restrict_on_delete();
            table.index(["company_id", "departs_on", "departure_time"]);
            table.index(["company_id", "tour_package_id"]);
            table.check("departures_min_pax_check", col("min_pax").ge(1));
        })
        .await?;

    tx.query(
        "ALTER TABLE departures
         ADD CONSTRAINT departures_capacity_check CHECK (capacity >= min_pax),
         ADD CONSTRAINT departures_decision_check CHECK (decision_on <= departs_on),
         ADD CONSTRAINT departures_cancellation_check CHECK ((status = 'cancelled') = (cancellation_reason IS NOT NULL))",
    )
    .statement()
    .await?;

    tx.query("SELECT isolate_by_company('departures')").statement().await?;

    Ok(())
}
