use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            table.string("logo").length(50).nullable();
        })
        .await?;

    tx.schema()
        .create("package_photos", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("tour_package_id");
            // The file's name in the company's folder, without the size...
            table.string("name").length(50);
            table.integer("width");
            table.integer("height");
            table.string("description").length(200);
            table.integer("position");
            table.timestamps();

            table.index(["company_id", "tour_package_id"]);
            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    tx.query("SELECT isolate_by_company('package_photos')")
        .statement()
        .await?;

    Ok(())
}
