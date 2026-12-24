use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("departures", |table| {
            table.string("group_chat_url").length(500).nullable();
        })
        .await
}
