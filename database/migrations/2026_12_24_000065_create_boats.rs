use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // Off until an Admin turns it on, because most companies have no boat to rent out...
            table.boolean("rents_boats").default(false);
        })
        .await?;
    tx.schema()
        .alter("vehicles", |table| {
            table.boolean("is_offered").default(false);
            // The last part of the address of its page...
            table.string("slug").length(120).nullable();
            table.text("description").nullable();
            table.string("length").length(40).nullable();
            table.integer("cabins").nullable();
            table.integer("overnight_guests").nullable();
            table.jsonb("videos").default("[]");

            table.unique(["company_id", "slug"]);
        })
        .await?;
    tx.schema()
        .create("boat_photos", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("vehicle_id");
            // The file's name in the company's folder, without the size...
            table.string("name").length(50);
            table.integer("width");
            table.integer("height");
            table.string("description").length(200);
            table.integer("position");
            table.timestamps();

            table.index(["company_id", "vehicle_id"]);
            table
                .foreign(["company_id", "vehicle_id"])
                .references("vehicles", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;
    tx.schema()
        .create("boat_trips", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("vehicle_id");
            table.big_integer("tour_package_id");
            table.big_integer("price_centavos");
            table.integer("included_guests");
            table.big_integer("extra_guest_centavos");
            table.timestamps();

            table.unique(["vehicle_id", "tour_package_id"]);
            table.index(["company_id", "tour_package_id"]);
            table
                .foreign(["company_id", "vehicle_id"])
                .references("vehicles", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;
    tx.schema()
        .create("boat_closures", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("vehicle_id");
            table.date("starts_on");
            table.date("ends_on");
            table.string("reason").length(200).nullable();
            table.timestamps();

            table.index(["company_id", "vehicle_id", "ends_on"]);
            table
                .foreign(["company_id", "vehicle_id"])
                .references("vehicles", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("departures", |table| {
            // The boat that one group has to itself, with what the price covers and what one more guest pays...
            table.big_integer("boat_id").nullable();
            table.integer("included_guests").nullable();
            table.big_integer("extra_guest_centavos").nullable();

            table.index(["company_id", "boat_id"]);
            table
                .foreign(["company_id", "boat_id"])
                .references("vehicles", ["company_id", "id"]);
        })
        .await?;

    for statement in [
        "ALTER TABLE vehicles
         ADD CONSTRAINT vehicles_offer_check CHECK (NOT is_offered OR (kind = 'boat' AND slug IS NOT NULL)),
         ADD CONSTRAINT vehicles_cabins_check CHECK (cabins >= 0),
         ADD CONSTRAINT vehicles_overnight_check CHECK (overnight_guests > 0)",
        "ALTER TABLE boat_trips
         ADD CONSTRAINT boat_trips_price_check CHECK (price_centavos > 0),
         ADD CONSTRAINT boat_trips_included_check CHECK (included_guests > 0),
         ADD CONSTRAINT boat_trips_extra_check CHECK (extra_guest_centavos >= 0)",
        "ALTER TABLE boat_closures ADD CONSTRAINT boat_closures_dates_check CHECK (ends_on >= starts_on)",
        "ALTER TABLE departures
         ADD CONSTRAINT departures_boat_check CHECK (
             boat_id IS NULL
             OR (is_private AND own_price_centavos IS NOT NULL AND included_guests > 0 AND extra_guest_centavos >= 0)
         )",
        "SELECT isolate_by_company('boat_photos')",
        "SELECT isolate_by_company('boat_trips')",
        "SELECT isolate_by_company('boat_closures')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
