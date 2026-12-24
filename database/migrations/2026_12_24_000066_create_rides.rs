use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // Off until an Admin turns it on, because many companies have no van to spare...
            table.boolean("rents_vans").default(false);
        })
        .await?;
    tx.schema()
        .alter("tour_packages", |table| {
            // A ride is sold, paid and cancelled like a trip, and appears in no list of trips...
            table.boolean("is_ride").default(false);
        })
        .await?;
    tx.schema()
        .create("rides", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("tour_package_id");
            table.string("starts_from").length(80);
            // Nothing when the van stays with the guests for some hours...
            table.string("goes_to").length(80).nullable();
            table.integer("minutes");
            table.integer("minutes_before").default(0);
            table.integer("minutes_after").default(0);
            table.string("first_pickup").length(5);
            table.string("last_pickup").length(5);
            table.string("waiting").length(200).nullable();
            table.timestamps();

            table.unique(["tour_package_id"]);
            // Lets a van refer to a ride together with its company...
            table.unique(["company_id", "id"]);
            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;
    tx.schema()
        .create("ride_vehicle", |table| {
            table.big_integer("company_id");
            table.big_integer("ride_id");
            table.big_integer("vehicle_id");

            table.unique(["ride_id", "vehicle_id"]);
            table.index(["company_id", "vehicle_id"]);
            table
                .foreign(["company_id", "ride_id"])
                .references("rides", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "vehicle_id"])
                .references("vehicles", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("departures", |table| {
            // From when until when a booked ride needs its van. Any other trip needs its vehicles for whole days...
            table.timestamp("busy_from").nullable();
            table.timestamp("busy_until").nullable();
        })
        .await?;
    tx.schema()
        .alter("bookings", |table| {
            // Encrypted, because they say where someone sleeps and when they fly...
            table.text("pickup_address").nullable();
            table.text("dropoff_address").nullable();
            table.text("flight_number").nullable();
        })
        .await?;

    for statement in [
        "ALTER TABLE rides
         ADD CONSTRAINT rides_minutes_check CHECK (
             minutes BETWEEN 1 AND 1440 AND minutes_before BETWEEN 0 AND 1440 AND minutes_after BETWEEN 0 AND 1440
         ),
         ADD CONSTRAINT rides_pickup_check CHECK (first_pickup <= last_pickup)",
        "ALTER TABLE departures
         ADD CONSTRAINT departures_busy_check CHECK (
             (busy_from IS NULL AND busy_until IS NULL)
             OR (busy_from < busy_until AND busy_until IS NOT NULL AND boat_id IS NOT NULL)
         )",
        "SELECT isolate_by_company('rides')",
        "SELECT isolate_by_company('ride_vehicle')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
