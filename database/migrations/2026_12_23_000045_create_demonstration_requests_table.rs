use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("demonstration_requests", |table| {
            table.id();
            table.string("name").length(100);
            table.string("company").length(150);
            table.string("email");
            table.string("phone").length(40).nullable();
            table.text("message").nullable();
            table.timestamps();
        })
        .await?;

    for statement in [
        "ALTER TABLE demonstration_requests ENABLE ROW LEVEL SECURITY",
        "ALTER TABLE demonstration_requests FORCE ROW LEVEL SECURITY",
        "CREATE POLICY platform_only ON demonstration_requests USING (is_platform())",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
