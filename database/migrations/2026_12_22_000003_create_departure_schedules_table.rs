use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("departure_schedules", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("tour_package_id");
            // Days of the week, from 1 for Monday to 7 for Sunday...
            table.jsonb("weekdays");
            table.date("starts_on");
            table.date("ends_on");
            table.string("departure_time").length(5);
            table.integer("min_pax");
            table.integer("capacity");
            table.integer("decision_days");
            table.timestamps();

            table.unique(["company_id", "id"]);
            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .restrict_on_delete();
            table.check("departure_schedules_min_pax_check", col("min_pax").ge(1));
            table.check("departure_schedules_decision_days_check", col("decision_days").ge(0));
        })
        .await?;

    tx.query(
        "ALTER TABLE departure_schedules
         ADD CONSTRAINT departure_schedules_capacity_check CHECK (capacity >= min_pax),
         ADD CONSTRAINT departure_schedules_ends_on_check CHECK (ends_on >= starts_on)",
    )
    .statement()
    .await?;

    tx.query("SELECT isolate_by_company('departure_schedules')")
        .statement()
        .await?;

    tx.schema()
        .create("blackout_dates", |table| {
            table.id();
            table.big_integer("company_id");
            table.date("starts_on");
            table.date("ends_on");
            table.string("reason").length(150);
            table.timestamps();

            table.index(["company_id", "ends_on"]);
        })
        .await?;

    tx.query("ALTER TABLE blackout_dates ADD CONSTRAINT blackout_dates_ends_on_check CHECK (ends_on >= starts_on)")
        .statement()
        .await?;

    tx.query("SELECT isolate_by_company('blackout_dates')")
        .statement()
        .await?;

    // Deleting a schedule leaves the departures it made. The unique key is what stops it from making one twice...
    for statement in [
        "ALTER TABLE departures ADD COLUMN departure_schedule_id bigint",
        "ALTER TABLE departures
         ADD CONSTRAINT departures_company_id_departure_schedule_id_foreign
         FOREIGN KEY (company_id, departure_schedule_id) REFERENCES departure_schedules (company_id, id)
         ON DELETE SET NULL (departure_schedule_id)",
        "CREATE UNIQUE INDEX departures_schedule_date_unique ON departures (departure_schedule_id, departs_on)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
