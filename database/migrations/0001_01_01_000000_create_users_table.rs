use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.big_integer("company_id").nullable();
            table.string("name");
            table.string("email");
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.enumeration("role", ["platform_admin", "admin", "manager", "field_staff"]);
            table.timestamp("suspended_at").nullable();
            table.integer("access_version").default(1);
            table.remember_token();
            table.timestamps();
        })
        .await?;

    for statement in [
        "SELECT isolate_by_company('users')",
        "CREATE POLICY platform_team ON users USING (company_id IS NULL AND is_platform())",
        "ALTER TABLE users
             ADD CONSTRAINT users_company_role_check CHECK ((company_id IS NULL) = (role = 'platform_admin')),
             ADD CONSTRAINT users_company_email_unique UNIQUE NULLS NOT DISTINCT (company_id, email)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
