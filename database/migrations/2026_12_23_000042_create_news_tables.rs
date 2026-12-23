use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            table.boolean("sends_news").default(false);
        })
        .await?;

    tx.schema()
        .create("subscribers", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("email");
            table.timestamp("asked_at");
            // Nobody gets news before they said yes from their own inbox...
            table.timestamp("confirmed_at").nullable();
            table.timestamps();

            table.unique(["company_id", "email"]);
        })
        .await?;

    tx.schema()
        .create("newsletters", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("subject").length(150);
            table.text("body");
            table.jsonb("package_ids");
            table.timestamp("sent_at").nullable();
            table.string("sent_by").nullable();
            table.integer("recipients").nullable();
            table.timestamps();
        })
        .await?;

    for sql in [
        "SELECT isolate_by_company('subscribers')",
        "SELECT isolate_by_company('newsletters')",
    ] {
        tx.query(sql).statement().await?;
    }

    Ok(())
}
