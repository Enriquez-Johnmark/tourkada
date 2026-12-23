use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("departures", |table| {
            // Empty means the package's price, whatever that is when someone books...
            table.big_integer("own_price_centavos").nullable();
        })
        .await?;
    tx.query("ALTER TABLE departures ADD CONSTRAINT departures_own_price_check CHECK (own_price_centavos > 0)")
        .statement()
        .await?;

    Ok(())
}
