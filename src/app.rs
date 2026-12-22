use laravel::foundation::ApplicationBuilder;
use laravel::time::ToSpan;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::tenancy::Tenancy;
use crate::http::middleware::{HandleInertiaRequests, enter_site, remember_ip_address};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.instance(PasswordRule::min(12));
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>().remember_for(30.days());
        })
        .with_routing(|routing, config| {
            let domain = Tenancy::domain(config);

            routing
                .web(move |route| routes::web::routes(route, &domain))
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(remember_ip_address)
                    .append(enter_site)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
