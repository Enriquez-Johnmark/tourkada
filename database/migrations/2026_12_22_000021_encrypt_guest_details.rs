use laravel::crypt;
use laravel::db::Transaction;
use laravel::time::civil::Date;

/// The most private details become unreadable to anyone who gets hold of the database or a backup of it. Names, emails
/// and phone numbers stay readable, because staff search for them.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "ALTER TABLE guests ALTER COLUMN birthday TYPE text USING birthday::text, ALTER COLUMN address TYPE text",
        "ALTER TABLE bookings
         ALTER COLUMN emergency_contact_name TYPE text, ALTER COLUMN emergency_contact_number TYPE text",
        "SELECT set_config('app.tenant', 'platform', true)",
    ] {
        tx.query(statement).statement().await?;
    }

    let companies = tx.query("SELECT id::text AS id FROM companies").select().await?;

    for company in &companies {
 // The queries name the company too, because a superuser skips row policies and would encrypt the rows again...
        tx.query("SELECT set_config('app.tenant', $1, true)")
            .bind(company.try_get::<String>("id")?)
            .statement()
            .await?;

        let guests = tx
            .query("SELECT id, birthday, address FROM guests
 WHERE company_id = current_company_id() AND (birthday IS NOT NULL OR address IS NOT NULL)")
            .select()
            .await?;

        for guest in &guests {
            let birthday: Option<String> = guest.try_get("birthday")?;
            let birthday = birthday.map(|day| day.parse::<Date>()).transpose()?;

            tx.query("UPDATE guests SET birthday = $1, address = $2 WHERE id = $3")
                .bind(birthday.map(crypt::encrypt).transpose()?)
                .bind(encrypted(guest.try_get("address")?)?)
                .bind(guest.try_get::<i64>("id")?)
                .statement()
                .await?;
        }

        let bookings = tx
            .query(
                "SELECT id, emergency_contact_name AS name, emergency_contact_number AS number FROM bookings
                 WHERE company_id = current_company_id()
 AND (emergency_contact_name IS NOT NULL OR emergency_contact_number IS NOT NULL)",
            )
            .select()
            .await?;

        for booking in &bookings {
            tx.query("UPDATE bookings SET emergency_contact_name = $1, emergency_contact_number = $2 WHERE id = $3")
                .bind(encrypted(booking.try_get("name")?)?)
                .bind(encrypted(booking.try_get("number")?)?)
                .bind(booking.try_get::<i64>("id")?)
                .statement()
                .await?;
        }
    }

    tx.query("SELECT set_config('app.tenant', '', true)").statement().await?;

    Ok(())
}

fn encrypted(text: Option<String>) -> laravel::Result<Option<String>> {
    text.map(|text| crypt::encrypt_string(&text)).transpose()
}
