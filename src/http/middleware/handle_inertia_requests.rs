use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::support;
use crate::http::handlers::setup;
use crate::models::{PortalPolicy, Post, User};
use crate::tenancy::{self, Site};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let site = request.extension::<Site>();
        let user = match site {
            Some(Site::Company(_) | Site::Platform) => request.user::<User>().await?,
            _ => None,
        };

        let auth = match &user {
            Some(user) => json!({
                "user": { "id": user.id, "name": user.name, "email": user.email, "role": user.role },
                "can": {
                    "manage_staff": user.can(PortalPolicy::manage_staff, ()).await?,
                    "manage_company": user.can(PortalPolicy::manage_company, ()).await?,
                    "manage_companies": user.can(PortalPolicy::manage_companies, ()).await?,
                    "view_audit_log": user.can(PortalPolicy::view_audit_log, ()).await?,
                    "manage_packages": user.can(PortalPolicy::manage_packages, ()).await?,
                    "book_as_agent": user.can(PortalPolicy::book_as_agent, ()).await?,
                },
                "needs_setup": user.can(PortalPolicy::manage_company, ()).await?
                    && !setup::missing_steps().await?.is_empty(),
            }),
            None => json!(null),
        };

        let is_platform = matches!(site, Some(Site::Platform));
        let mut support_until = None;
        let mut contact = json!(null);
        let mut has_posts = false;
        let (site_name, brand_color, logo) = match site {
            Some(Site::Company(_)) => {
                // Read again, because this request may have just changed it...
                let company = tenancy::company().await?;
                support_until = support::open_until(&company);
                contact = json!({
                    "email": company.contact_email,
                    "phone": company.contact_phone,
                    "address": company.address,
                    "dot_accreditation": company.dot_accreditation,
                });

                has_posts = Post::query().filter(Post::is_live()).exists().await?;

                (company.name, company.brand_color, company.logo)
            }
            _ => (laravel::config().app.name.clone(), None, None),
        };

        // Everyone who can see the bookings may know that someone else can see them too...
        let support = match (support_until, &user) {
            (Some(until), Some(user)) if user.can(PortalPolicy::manage_packages, ()).await? => {
                json!({ "until": until, "visitors": support::visitors().await? })
            }
            _ => json!(null),
        };

        Ok(props! {
            site => json!({
                "name": site_name,
                "brand_color": brand_color,
                "logo": logo,
                "is_platform": is_platform,
                "contact": contact,
                "has_posts": has_posts,
            }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => auth,
            support => support,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
