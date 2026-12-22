use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Preload};
use laravel::http::layer;
use laravel::time::ToSpan;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{DefaultPredicate, NotForContentType, Predicate};

use crate::config::tenancy::Tenancy;
use crate::http::middleware::{HandleInertiaRequests, browser_rules, enter_site, remember_ip_address};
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
        .with_head(|head, _| {
            head.defaults(Head::new().preload("/fonts/instrument-sans-5.3.1-latin.woff2", Preload::Font));
        })
        .with_middleware(|middleware, _| {
            middleware
                .append(layer(CompressionLayer::new().compress_when(
                    // Fonts are compressed already...
                    DefaultPredicate::new().and(NotForContentType::const_new("font/")),
                )))
                .append(browser_rules);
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
