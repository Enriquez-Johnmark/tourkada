use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for change in [
        "ALTER TABLE users
         DROP CONSTRAINT users_role_check,
         ADD CONSTRAINT users_role_check
             CHECK (role IN ('platform_admin', 'admin', 'manager', 'field_staff', 'agent'))",
        // An agent who brought bookings can be suspended, never deleted, so nobody loses track of who brought them...
        "ALTER TABLE bookings
         ADD COLUMN agent_id bigint,
         ADD CONSTRAINT bookings_company_id_agent_id_foreign
             FOREIGN KEY (company_id, agent_id) REFERENCES users (company_id, id)",
        "CREATE INDEX bookings_company_id_agent_id_index ON bookings (company_id, agent_id)",
    ] {
        tx.query(change).statement().await?;
    }

    Ok(())
}
