use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notices", |table| {
            table.id();
            table.string("body").length(500);
            table.timestamp("shows_until");
            table.timestamps();
        })
        .await?;

    // Every company may read what the Tourkada team tells them, and only the team may write it...
    for statement in [
        "ALTER TABLE notices ENABLE ROW LEVEL SECURITY",
        "ALTER TABLE notices FORCE ROW LEVEL SECURITY",
        "CREATE POLICY everyone_reads ON notices FOR SELECT USING (true)",
        "CREATE POLICY platform_writes ON notices USING (is_platform())",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
