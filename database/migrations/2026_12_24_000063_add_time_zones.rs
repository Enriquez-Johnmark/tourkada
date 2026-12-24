use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        // Whose clock a trip follows...
        "ALTER TABLE tour_packages ADD COLUMN time_zone text NOT NULL DEFAULT 'Asia/Manila'",
        // ...which every departure has too, because nearly everything about a trip needs the moment it leaves.
        "ALTER TABLE departures ADD COLUMN time_zone text NOT NULL DEFAULT 'Asia/Manila'",
        "CREATE FUNCTION follow_clock_of_package() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             -- Without a package that this company can see, the foreign key refuses it...
             NEW.time_zone := coalesce((SELECT time_zone FROM tour_packages WHERE id = NEW.tour_package_id), 'Asia/Manila');
             RETURN NEW;
         END $$",
        "CREATE TRIGGER follow_clock_of_package BEFORE INSERT OR UPDATE OF tour_package_id ON departures
             FOR EACH ROW EXECUTE FUNCTION follow_clock_of_package()",
        "CREATE FUNCTION give_clock_to_departures() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             UPDATE departures SET time_zone = NEW.time_zone WHERE tour_package_id = NEW.id;
             RETURN NULL;
         END $$",
        "CREATE TRIGGER give_clock_to_departures AFTER UPDATE OF time_zone ON tour_packages
             FOR EACH ROW WHEN (OLD.time_zone <> NEW.time_zone) EXECUTE FUNCTION give_clock_to_departures()",
    ] {
        tx.query(sql).statement().await?;
    }

    Ok(())
}
