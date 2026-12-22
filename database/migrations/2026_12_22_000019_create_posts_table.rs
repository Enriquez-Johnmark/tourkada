use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.big_integer("company_id");
            table.string("title").length(150);
            table.string("slug").length(150);
            table.string("summary").length(320).nullable();
            // Markdown, drawn without any HTML that someone typed...
            table.text("body").nullable();
            table.string("category").length(60).nullable();
            table.jsonb("tags");
            table.jsonb("cover").nullable();
            // Empty for a draft, and in the future for a scheduled post...
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.unique(["company_id", "slug"]);
            table.index(["company_id", "published_at"]);
        })
        .await?;

    tx.query("SELECT isolate_by_company('posts')").statement().await?;

    Ok(())
}
