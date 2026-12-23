use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // One row for each package and day, with nothing about who came...
    tx.schema()
        .create("visits", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("tour_package_id");
            table.date("day");
            table.integer("opened").default(0);
            table.integer("started").default(0);

            table.unique(["company_id", "tour_package_id", "day"]);
            table.index(["company_id", "day"]);
            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    tx.query("SELECT isolate_by_company('visits')").statement().await?;

    Ok(())
}
