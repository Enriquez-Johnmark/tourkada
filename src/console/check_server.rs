use laravel::config::Config;
use laravel::config::app::Environment;
use laravel::config::filesystems::DiskConfig;
use laravel::config::session::Driver;
use laravel::console::{Console, command};
use laravel::db;

/// Look for settings that would leak data or lose it. Run it before each release, so that a wrong one stops it.
#[command("platform:check")]
async fn check_server(console: &mut Console) -> laravel::Result<u8> {
    let config = laravel::config();
    let mut problems = problems(&config);

    let skips_policies = db::query!("SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = session_user")
        .scalar::<bool>()
        .await?;

    if skips_policies != Some(false) {
        problems.push(
            "The database login can skip the rules that keep companies apart. Make a plain one with \
             platform:database-login, and set it as DATABASE_URL.",
        );
    }

    for problem in &problems {
        console.error(problem);
    }

    if config.mail.default == "log" {
        console.warn("No email leaves this server. MAIL_MAILER is log, so emails are only written to the log.");
    } else if config.mail.from.email().ends_with("@example.com") {
        console.warn("Emails come from an example address. Set MAIL_FROM_ADDRESS to one of yours.");
    }

    if !problems.is_empty() {
        return Ok(1);
    }

    console.success("The settings are safe to go live with.");

    Ok(0)
}

fn problems(config: &Config) -> Vec<&'static str> {
    let keeps_files_here = matches!(
        config.filesystems.disks.get(&config.filesystems.default),
        None | Some(DiskConfig::Local(_))
    );

    [
        (config.app.env != Environment::Production, "Set APP_ENV to production."),
        (
            config.app.debug,
            "Set APP_DEBUG to false. Errors show secrets while it is on.",
        ),
        (
            config.app.key.is_none(),
            "Set APP_KEY. Guests' private details are encrypted with it.",
        ),
        (
            !config.app.url.starts_with("https://"),
            "Set APP_URL to the main address, starting with https://.",
        ),
        (
            config.session.domain.is_some(),
            "Leave SESSION_DOMAIN empty, or a sign-in at one company is sent to the others.",
        ),
        (
            config.session.driver != Driver::Database,
            "Set SESSION_DRIVER to database. A cookie is too small for a long form, and then nobody can save it.",
        ),
        (
            config.queue.default != "database",
            "Set QUEUE_CONNECTION to database, and run queue:work.",
        ),
        (
            config.cache.default != "database",
            "Set CACHE_STORE to database, so that every copy of the app shares its limits.",
        ),
        (
            config.app.laravel_cloud && keeps_files_here,
            "Attach a private bucket and make it the default disk. This server's own files are erased at each release.",
        ),
    ]
    .into_iter()
    .filter_map(|(is_wrong, problem)| is_wrong.then_some(problem))
    .collect()
}

#[cfg(test)]
mod tests {
    use laravel::config::{Config, Env};

    use super::problems;

    const SAFE: [(&str, &str); 7] = [
        ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        ("APP_URL", "https://tourkada.test"),
        ("SESSION_DRIVER", "database"),
        ("QUEUE_CONNECTION", "database"),
        ("CACHE_STORE", "database"),
        ("LARAVEL_CLOUD", "1"),
        (
            "LARAVEL_CLOUD_DISK_CONFIG",
            r#"[{"disk":"pictures","bucket":"fls-1","access_key_id":"key","access_key_secret":"secret","url":null,
                 "endpoint":"https://account.r2.cloudflarestorage.com","is_default":true}]"#,
        ),
    ];

    fn found(change: Option<(&'static str, &'static str)>) -> Vec<&'static str> {
        let settings = SAFE
            .into_iter()
            .filter(|(name, _)| change.is_none_or(|(changed, _)| changed != *name))
            .chain(change);

        problems(&Config::from_env(&Env::from_iter(settings)))
    }

    #[test]
    fn each_unsafe_setting_is_named_and_a_safe_server_passes() {
        assert_eq!(found(None), Vec::<&str>::new());

        for (change, named) in [
            (("APP_ENV", "local"), "APP_ENV"),
            (("APP_DEBUG", "true"), "APP_DEBUG"),
            (("APP_KEY", ""), "APP_KEY"),
            (("APP_URL", "http://tourkada.test"), "APP_URL"),
            (("SESSION_DOMAIN", ".tourkada.test"), "SESSION_DOMAIN"),
            (("SESSION_DRIVER", "cookie"), "SESSION_DRIVER"),
            (("QUEUE_CONNECTION", "sync"), "QUEUE_CONNECTION"),
            (("CACHE_STORE", "memory"), "CACHE_STORE"),
            (("LARAVEL_CLOUD_DISK_CONFIG", "[]"), "bucket"),
        ] {
            let problems = found(Some(change));
            assert_eq!(problems.len(), 1, "{change:?}: {problems:?}");
            assert!(problems[0].contains(named), "{change:?}: {problems:?}");
        }
    }
}
