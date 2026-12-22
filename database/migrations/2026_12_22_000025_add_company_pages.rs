use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // Markdown, drawn without any HTML that someone typed...
            table.text("about").nullable();
            table.jsonb("about_photo").nullable();
        })
        .await?;

    tx.query("ALTER TABLE companies ADD COLUMN questions jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;

    Ok(())
}
