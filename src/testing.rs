use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model::create;

use crate::models::Company;
use crate::tenancy;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

/// The company most tests work in. Records created directly in the test belong to it.
pub async fn red_carabao() -> laravel::Result<Company> {
    let company = create!(Company::factory() { name: "Red Carabao", slug: "red-carabao" }).await?;
    tenancy::assume(&company).await?;

    Ok(company)
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_NAME", "Tourkada"),
            // Requests in tests go to this company unless they name another address...
            ("APP_URL", "http://red-carabao.tourkada.test"),
            ("APP_DOMAIN", "tourkada.test"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
