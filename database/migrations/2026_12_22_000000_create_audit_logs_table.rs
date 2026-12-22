use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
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

            table.index(["area", "id"]);
            table.index(["area", "subject_id"]);
        })
        .await?;

    tx.query(
        "CREATE FUNCTION reject_audit_log_change() RETURNS trigger LANGUAGE plpgsql AS $$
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

    Ok(())
}
