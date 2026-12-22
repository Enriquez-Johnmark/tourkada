use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            // Both are encrypted. They would let anyone who reads the database make codes...
            table.text("two_step_secret").nullable();
            table.text("recovery_codes").nullable();
            table.timestamp("two_step_confirmed_at").nullable();
            table.big_integer("two_step_used").nullable();
        })
        .await?;

    tx.query(
        "ALTER TABLE users ADD CONSTRAINT users_two_step_check
         CHECK ((two_step_confirmed_at IS NULL) = (two_step_secret IS NULL))",
    )
    .statement()
    .await?;

    Ok(())
}
