use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{boats, conversations, gift_vouchers, invoices, payments, rides, support};
use crate::help;
use crate::http::handlers::public::places;
use crate::http::handlers::setup;
use crate::models::{GiftVoucher, Notice, PortalPolicy, Post, Review, Theme, TripReach, User};
use crate::tenancy::{self, Site};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let site = request.extension::<Site>();
        let user = match site {
            Some(Site::Company(_) | Site::Platform) => request.user::<User>().await?,
            _ => None,
        };

        // On the heap, because this is part of every request and a thread's stack is small...
        let auth = Box::pin(auth(user.as_ref())).await?;
        let is_platform = matches!(site, Some(Site::Platform));
        let mut support_until = None;
        let mut contact = json!(null);
        let mut has = json!({ "posts": false, "reviews": false, "about": false, "impact": false, "questions": false, "payments": false, "destinations": false, "trips_abroad": false, "boats": false, "rides": false, "gift_vouchers": false, "registration": false });
        let mut is_answering = false;
        let (site_name, brand_color, theme, logo) = match site {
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

                has = json!({
                    "posts": Box::pin(Post::query().filter(Post::is_live()).exists()).await?,
                    "reviews": Box::pin(Review::query().filter(Review::is_shown()).exists()).await?,
                    "about": company.about.is_some(),
                    "impact": company.impact.is_some(),
                    "questions": !company.questions.is_empty(),
                    "private_trips": company.takes_private_trips,
                    "news": company.sends_news,
                    "payments": Box::pin(payments::takes()).await?,
                    "destinations": Box::pin(places::is_choice(company.reach())).await?,
                    "boats": Box::pin(boats::has_offers(&company)).await?,
                    "rides": Box::pin(rides::has_offers(&company)).await?,
                    "registration": company.bir_certificate.is_some(),
                    "gift_vouchers": Box::pin(gift_vouchers::are_on_sale(&company)).await?
                        || Box::pin(gift_vouchers::are_in_use()).await?,
                    "trips_abroad": company.reach() == TripReach::SeveralCountries,
                });
                is_answering = Box::pin(conversations::office_is_here()).await?;

                (company.name, company.brand_color, company.theme, company.logo)
            }
            _ => (laravel::config().app.name.clone(), None, Theme::default(), None),
        };

        // Everyone who can see the bookings may know that someone else can see them too...
        let support = match (support_until, &user) {
            (Some(until), Some(user)) if user.can(PortalPolicy::manage_packages, ()).await? => {
                json!({ "until": until, "visitors": support::visitors().await? })
            }
            _ => json!(null),
        };

        let (help, notices) = match &user {
            Some(user) => (
                help::about(request.path(), user.role).map(|topic| topic.slug),
                Box::pin(
                    Notice::query()
                        .filter(Notice::is_shown())
                        .order_by(Notice::id.asc())
                        .get(),
                )
                .await?,
            ),
            None => (None, Vec::new()),
        };

        Ok(props! {
            help => help,
            notices => notices,
            site => json!({
                "name": site_name,
                "brand_color": brand_color,
                "theme": theme,
                "logo": logo,
                "is_platform": is_platform,
                "contact": contact,
                "has": has,
                "is_answering": is_answering,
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

/// Who is signed in, what they may do and what waits for them.
async fn auth(user: Option<&User>) -> laravel::Result<Value> {
    let Some(user) = user else {
        return Ok(json!(null));
    };
    let manages_packages = user.can(PortalPolicy::manage_packages, ()).await?;
    let manages_company = user.can(PortalPolicy::manage_company, ()).await?;

    Ok(json!({
        "user": { "id": user.id, "name": user.name, "email": user.email, "role": user.role },
        "can": {
            "manage_staff": user.can(PortalPolicy::manage_staff, ()).await?,
            "manage_company": manages_company,
            "manage_companies": user.can(PortalPolicy::manage_companies, ()).await?,
            "view_audit_log": user.can(PortalPolicy::view_audit_log, ()).await?,
            "manage_packages": manages_packages,
            "book_as_agent": user.can(PortalPolicy::book_as_agent, ()).await?,
        },
        "rents_vans": manages_packages && tenancy::company().await?.rents_vans,
        "has_vouchers": manages_packages
            && (tenancy::company().await?.sells_gift_vouchers || GiftVoucher::query().exists().await?),
        "invoices_waiting": if manages_packages && invoices::are_kept().await? {
            Some(invoices::to_write().await?)
        } else {
            None
        },
        "needs_setup": manages_company && !setup::missing_steps().await?.is_empty(),
        "messages_waiting": if manages_packages { conversations::waiting().await? } else { 0 },
        "payments_waiting": if manages_packages { payments::to_check().await? } else { 0 },
    }))
}
