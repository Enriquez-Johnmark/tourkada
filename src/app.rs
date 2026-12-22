use laravel::foundation::ApplicationBuilder;
use laravel::time::ToSpan;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, remember_ip_address};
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
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(remember_ip_address)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
