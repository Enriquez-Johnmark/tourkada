use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            // Empty for what the platform team does on its own site...
            table.big_integer("company_id").nullable();
            // No foreign key, so history survives when a staff account is deleted...
            table.big_integer("actor_id").nullable().index();
            table.string("actor_name").nullable();
            table.string("area").length(20);
            table.string("action").length(50);
            table.big_integer("subject_id").nullable();
            table.string("subject_label").nullable();
            table.jsonb("before").nullable();
            table.jsonb("after").nullable();
            table.string("ip_address").length(45).nullable();
            table.timestamp("created_at");

            table.index(["company_id", "id"]);
            table.index(["company_id", "area", "id"]);
        })
        .await?;

    tx.query(
        "CREATE OR REPLACE FUNCTION reject_audit_log_change() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'audit_logs is append-only'; END $$",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE TRIGGER audit_logs_append_only BEFORE UPDATE OR DELETE ON audit_logs
         FOR EACH ROW EXECUTE FUNCTION reject_audit_log_change()",
    )
    .statement()
    .await?;

    for statement in [
        "SELECT isolate_by_company('audit_logs')",
        "CREATE POLICY platform_history ON audit_logs USING (company_id IS NULL AND is_platform())",
        "REVOKE UPDATE, DELETE ON audit_logs FROM tourkada_app",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
