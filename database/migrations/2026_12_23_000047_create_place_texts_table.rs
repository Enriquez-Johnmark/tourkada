use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("place_texts", |table| {
            table.id();
            table.big_integer("company_id");
            // A place is only a word on a package, so its text finds it by the last part of its address...
            table.string("slug");
            table.string("name");
            table.text("body");
            table.timestamps();

            table.unique(["company_id", "slug"]);
        })
        .await?;
    tx.query("SELECT isolate_by_company('place_texts')").statement().await?;

    Ok(())
}
