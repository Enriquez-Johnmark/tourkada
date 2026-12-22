use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Robots};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{
    audit_logs, home, invitations, package_archives, package_publications, packages, passwords, sessions, staff,
    staff_invitations, staff_password_resets, staff_sessions, staff_suspensions,
};
use crate::http::middleware::{end_revoked_sessions, require_admin, require_manager};

pub fn routes(route: &mut Router) {
    route.with_head(Head::new().robots(Robots::None)).group(portal);

    route.fallback(async || laravel::abort(404));
}

fn portal(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Sign in"));
        route.post("/login", sessions::store);
        route
            .get("/forgot-password", passwords::create)
            .with_head(Head::new().title("Forgot password"));
        route.post("/forgot-password", passwords::store);
        route
            .get("/reset-password/{token}", passwords::edit)
            .with_head(Head::new().title("Choose a new password"));
        route.post("/reset-password", passwords::update);
    });

    route.middleware(ValidateSignature).group(|route| {
        route
            .get("/invitations/{id}/{version}", invitations::show)
            .with_head(Head::new().title("Accept your invitation"));
        route.post("/invitations/{id}/{version}", invitations::update);
    });

    route.middleware((Authenticate, end_revoked_sessions)).group(|route| {
        route
            .get("/", home::show)
            .with_head(Head::new().title("Your departures"));
        route.post("/logout", sessions::destroy);

        route.middleware(require_manager).group(|route| {
            route
                .get("/packages", packages::index)
                .with_head(Head::new().title("Packages"));
            route
                .get("/packages/create", packages::create)
                .with_head(Head::new().title("New package"));
            route.post("/packages", packages::store);
            route
                .get("/packages/{tour_package}/edit", packages::edit)
                .with_head(Head::new().title("Edit package"));
            route.put("/packages/{tour_package}", packages::update);
            route.post("/packages/{tour_package}/publication", package_publications::store);
            route.delete("/packages/{tour_package}/publication", package_publications::destroy);
            route.post("/packages/{tour_package}/archive", package_archives::store);
            route.delete("/packages/{tour_package}/archive", package_archives::destroy);
        });

        route.middleware(require_admin).group(|route| {
            route.get("/staff", staff::index).with_head(Head::new().title("Staff"));
            route
                .get("/staff/create", staff::create)
                .with_head(Head::new().title("Invite someone"));
            route.post("/staff", staff::store);
            route
                .get("/staff/{user}/edit", staff::edit)
                .with_head(Head::new().title("Edit staff"));
            route.put("/staff/{user}", staff::update);
            route.delete("/staff/{user}", staff::destroy);
            route.post("/staff/{user}/suspension", staff_suspensions::store);
            route.delete("/staff/{user}/suspension", staff_suspensions::destroy);
            route.post("/staff/{user}/invitation", staff_invitations::store);
            route.post("/staff/{user}/password-reset", staff_password_resets::store);
            route.delete("/staff/{user}/sessions", staff_sessions::destroy);

            route
                .get("/audit-log", audit_logs::index)
                .with_head(Head::new().title("Audit log"));
        });
    });
}
