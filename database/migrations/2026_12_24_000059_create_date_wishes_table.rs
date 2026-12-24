use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tour_packages", |table| {
            // In the company's own words, such as "March 2027"...
            table.string("expected_when").length(60).nullable();
        })
        .await?;
    tx.schema()
        .create("date_wishes", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("tour_package_id");
            table.string("email");
            table.timestamps();

            table.unique(["company_id", "tour_package_id", "email"]);
            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE date_wishes ADD CONSTRAINT date_wishes_email_check CHECK (email = lower(email))",
        "SELECT isolate_by_company('date_wishes')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
