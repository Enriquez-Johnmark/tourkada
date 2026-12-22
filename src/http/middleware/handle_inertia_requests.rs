use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{PortalPolicy, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let auth = match request.user::<User>().await? {
            Some(user) => json!({
                "user": { "id": user.id, "name": user.name, "email": user.email, "role": user.role },
                "can": {
                    "manage_staff": user.can(PortalPolicy::manage_staff, ()).await?,
                    "view_audit_log": user.can(PortalPolicy::view_audit_log, ()).await?,
                    "manage_packages": user.can(PortalPolicy::manage_packages, ()).await?,
                },
            }),
            None => json!(null),
        };

        Ok(props! {
            app_name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => auth,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
