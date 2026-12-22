use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model::create;

use crate::models::{BlackoutDate, Company, Departure, DepartureSchedule, TourPackage, User};
use crate::tenancy::{self, Tenant};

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

/// A second company, whose records Red Carabao must never see. "Isla Verde" is in every name it has.
pub struct Neighbour {
    pub company: Company,
    pub admin: User,
    pub package: TourPackage,
    pub departure: Departure,
    pub schedule: DepartureSchedule,
    pub blackout: BlackoutDate,
}

/// Create the second company. Give its Admin the email address of someone at Red Carabao to test shared addresses.
pub async fn isla_verde(email: &str) -> laravel::Result<Neighbour> {
    let company = create!(Company::factory() { name: "Isla Verde", slug: "isla-verde" }).await?;

    tenancy::within(Tenant::Company(company.id), async || {
        let admin = create!(User::factory().admin() {
            name: "Isla Verde Admin",
            email: email,
            password: "another-password",
        })
        .await?;
        let package = create!(TourPackage::factory() { title: "Isla Verde Dive", slug: "same-address" }).await?;
        let departure = Departure::factory()
            .for_(Departure::tour_package, &package)
            .create()
            .await?;
        departure.staff().attach(&admin).await?;
        let schedule = DepartureSchedule::factory()
            .for_(DepartureSchedule::tour_package, &package)
            .create()
            .await?;
        let blackout = create!(BlackoutDate::factory() { reason: "Isla Verde Fiesta" }).await?;

        Ok(Neighbour {
            company,
            admin,
            package,
            departure,
            schedule,
            blackout,
        })
    })
    .await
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
