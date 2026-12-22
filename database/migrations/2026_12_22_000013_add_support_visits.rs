use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for change in [
        // Until this moment, the Tourkada team may start a visit...
        "ALTER TABLE companies ADD COLUMN support_allowed_until timestamptz",
        "ALTER TABLE users
         ADD COLUMN support_until timestamptz,
         DROP CONSTRAINT users_role_check,
         ADD CONSTRAINT users_role_check
             CHECK (role IN ('platform_admin', 'admin', 'manager', 'field_staff', 'agent', 'support')),
         ADD CONSTRAINT users_support_check CHECK ((role = 'support') = (support_until IS NOT NULL))",
    ] {
        tx.query(change).statement().await?;
    }

    Ok(())
}
