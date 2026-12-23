use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // Off until an Admin turns it on, because not every company runs them...
            table.boolean("takes_private_trips").default(false);
        })
        .await?;
    tx.schema()
        .alter("conversations", |table| {
            table.jsonb("trip_request").nullable();
        })
        .await?;
    tx.schema()
        .alter("departures", |table| {
            table.boolean("is_private").default(false);
            table.string("private_code").length(20).nullable();
        })
        .await?;
    tx.query(
        "ALTER TABLE departures
         ADD CONSTRAINT departures_private_code_check CHECK (is_private = (private_code IS NOT NULL))",
    )
    .statement()
    .await?;

    Ok(())
}
