use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The company's own email service. Without one, Tourkada's own service sends its emails...
    tx.schema()
        .create("email_accounts", |table| {
            table.id();
            table.big_integer("company_id").unique();
            table.string("address");
            table.string("server");
            table.integer("port");
            table.string("username");
            table.text("password");
            table.timestamp("confirmed_at").nullable();
            table.text("problem").nullable();
            table.timestamp("problem_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.query("SELECT isolate_by_company('email_accounts')")
        .statement()
        .await?;

    Ok(())
}
