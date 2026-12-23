use laravel::config::database::Source;
use laravel::console::{Console, command};
use laravel::db;

/// Make the database login that the app uses, on a new server. The login that a host hands out often skips row
/// policies, and then a mistake in the code could show one company another's data.
#[command("platform:database-login")]
async fn create_database_login(
    /// What to call it. Two sites on one database server need two names.
    #[arg(long, default_value = "tourkada_site")]
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let has_tables = db::query!(
        "SELECT EXISTS (SELECT 1 FROM pg_class WHERE relnamespace = 'public'::regnamespace AND relkind = 'r')"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or_default();

    if has_tables {
        console.error("This database has tables already, which belong to another login. Start with an empty one.");

        return Ok(1);
    }

    let config = laravel::config();
    let Some(Source::Url(url)) = config
        .database
        .connections
        .get(&config.database.default)
        .map(|connection| &connection.source)
    else {
        console.error("Set DATABASE_URL to the login that the host gave you.");

        return Ok(1);
    };
    let password = laravel::str::random(40);

    db::transaction(async |_| {
        db::query!(
            "SELECT set_config('setup.name', {name}::text, true), set_config('setup.password', {password}::text, true)"
        )
        .select_one()
        .await?;

        // It may create roles, because the first migration makes `tourkada_app`...
        db::query!(
            "DO $$
             DECLARE
                 login text := current_setting('setup.name');
             BEGIN
                 IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = login) THEN
                     EXECUTE format('CREATE ROLE %I', login);
                 END IF;
                 EXECUTE format('ALTER ROLE %I LOGIN CREATEROLE PASSWORD %L', login, current_setting('setup.password'));
                 EXECUTE format('GRANT %I TO %I', login, current_user);
                 EXECUTE format('ALTER DATABASE %I OWNER TO %I', current_database(), login);
             END $$"
        )
        .statement()
        .await?;

        Ok(())
    })
    .await?;

    console.success(
        "The login is ready, and it owns this database. Set this as the app's DATABASE_URL, and keep it secret:",
    );
    console.line(with_login(url, &name, &password));

    Ok(0)
}

/// The same database, opened by another login. Always over an encrypted connection, except on this machine.
fn with_login(url: &str, name: &str, password: &str) -> String {
    let (scheme, rest) = url.split_once("://").unwrap_or(("postgres", url));
    let (authority, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    let server = authority.rsplit_once('@').map_or(authority, |(_, server)| server);
    let is_here = ["127.0.0.1", "localhost", "[::1]"]
        .iter()
        .any(|here| server.starts_with(here));
    let encryption = match (is_here || path.contains("sslmode="), path.contains('?')) {
        (true, _) => "",
        (false, true) => "&sslmode=require",
        (false, false) => "?sslmode=require",
    };

    format!("{scheme}://{name}:{password}@{server}{path}{encryption}")
}

#[cfg(test)]
mod tests {
    use super::with_login;

    #[test]
    fn the_new_login_opens_the_same_database_over_an_encrypted_connection() {
        for (from, to) in [
            (
                "postgres://host:p%40ss@db.example.com:5432/main",
                "postgres://site:secret@db.example.com:5432/main?sslmode=require",
            ),
            (
                "postgresql://host:x@db.example.com/main?options=a%3Db",
                "postgresql://site:secret@db.example.com/main?options=a%3Db&sslmode=require",
            ),
            (
                "postgres://host:x@db.example.com/main?sslmode=verify-full",
                "postgres://site:secret@db.example.com/main?sslmode=verify-full",
            ),
            (
                "postgres://postgres@127.0.0.1/main",
                "postgres://site:secret@127.0.0.1/main",
            ),
        ] {
            assert_eq!(with_login(from, "site", "secret"), to);
        }
    }
}
