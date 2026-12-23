use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // The top of the booking site. Empty ones show our own words, and the photo of the next trip...
            table.string("headline").nullable();
            table.string("headline_text").nullable();
            table.jsonb("headline_photo").nullable();
        })
        .await
}
