use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tour_packages", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("title");
            table.string("slug");
            table.enumeration("status", ["draft", "published", "archived"]).default("draft");
            table.text("summary").nullable();
            table.jsonb("itinerary").default("[]");
            table.jsonb("inclusions").default("[]");
            table.jsonb("exclusions").default("[]");
            table.text("check_in_info").nullable();
            table.text("briefing_info").nullable();
            table.string("meeting_point").nullable();
            table.string("departure_time").length(5).nullable();
            table.string("arrival_time").length(5).nullable();
            table.big_integer("base_price_centavos");
            table.jsonb("extra_rates").default("[]");
            table.enumeration("downpayment_type", ["percent", "fixed", "full"]);
            table.integer("downpayment_percent").nullable();
            table.big_integer("downpayment_centavos").nullable();
            table.big_integer("non_refundable_centavos").default(0);
            table.integer("min_pax");
            table.integer("max_pax");
            table.integer("booking_cutoff_hours");
            table.integer("decision_days").default(7);
            table.string("seo_title").nullable();
            table.string("seo_description").length(320).nullable();
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.unique(["company_id", "slug"]);
            table.index(["company_id", "status", "title"]);
            table.check("tour_packages_price_check", col("base_price_centavos").ge(0));
            table.check("tour_packages_non_refundable_check", col("non_refundable_centavos").ge(0));
            table.check("tour_packages_min_pax_check", col("min_pax").ge(1));
        })
        .await?;

    tx.query(
        "ALTER TABLE tour_packages
         ADD CONSTRAINT tour_packages_pax_check CHECK (max_pax >= min_pax),
         ADD CONSTRAINT tour_packages_downpayment_check CHECK (
             (downpayment_type = 'percent' AND downpayment_percent BETWEEN 1 AND 99 AND downpayment_centavos IS NULL)
             OR (downpayment_type = 'fixed' AND downpayment_centavos BETWEEN 1 AND base_price_centavos AND downpayment_percent IS NULL)
             OR (downpayment_type = 'full' AND downpayment_percent IS NULL AND downpayment_centavos IS NULL)
         )",
    )
    .statement()
    .await?;

    tx.query("SELECT isolate_by_company('tour_packages')").statement().await?;

    Ok(())
}
