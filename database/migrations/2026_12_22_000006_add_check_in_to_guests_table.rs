use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("guests", |table| {
            table.timestamp("arrived_at").nullable();
            table.timestamp("no_show_at").nullable();
            // Why a Manager decided that the no-show costs the guest nothing...
            table.string("no_show_override_reason").length(500).nullable();
        })
        .await?;

    tx.query(
        "ALTER TABLE guests
         ADD CONSTRAINT guests_check_in_check CHECK (arrived_at IS NULL OR no_show_at IS NULL),
         ADD CONSTRAINT guests_no_show_override_check CHECK (no_show_override_reason IS NULL OR no_show_at IS NOT NULL)",
    )
    .statement()
    .await?;

    Ok(())
}
