use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{audit, companies};
use crate::models::{AuditAction, Company, CompanyStatus, Role, User};
use crate::tenancy::{self, Tenant};

const HOURS: i64 = 24;

/// When the company's permission for a visit ends, if it allows one now.
pub fn open_until(company: &Company) -> Option<Timestamp> {
    company
        .support_allowed_until
        .filter(|until| company.status == CompanyStatus::Active && *until > laravel::now().timestamp())
}

/// Let the Tourkada team open this company's account for a day.
pub async fn allow(actor: &User) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut company = companies::lock(tenancy::company().await?.id).await?;
        let until = laravel::now().timestamp() + HOURS.hours();
        update!(company {
            support_allowed_until: until
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::SupportAllowed,
            &company,
            None,
            json!({ "until": until }),
        )
        .await
    })
    .await
}

/// Take the permission back and end every visit at once.
pub async fn stop(actor: &User) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut company = companies::lock(tenancy::company().await?.id).await?;
        update!(company {
            support_allowed_until: None
        })
        .await?;
        update!(User::query().filter(User::role.eq(Role::Support) & User::support_until.gt(laravel::now())) {
            support_until: laravel::now(),
        })
        .await?;

        audit::event(actor, AuditAction::SupportStopped, &company).await
    })
    .await
}

/// Start a visit and return the person's account at the company. They have no password there, so only the link that
/// `handlers::support_visits` makes signs them in.
pub async fn start_visit(actor: &User, id: u64, reason: &str) -> laravel::Result<(Company, User)> {
    db::transaction(async |_| {
        let company = companies::lock(id).await?;
        let Some(until) = open_until(&company) else {
            invalid!(reason => "The company doesn't allow a visit now. Ask an Admin there to open Support access in Settings.");
        };
        let email = visitor_email(actor.id);

        let visitor = tenancy::within(Tenant::Company(company.id), async || {
            let visitor = match User::first_where(User::email.eq(&email)).await? {
                Some(mut visitor) => {
                    update!(visitor { support_until: until })
                    .await?;

                    visitor
                }
                None => {
                    create!(User {
                        name: format!("{} (Tourkada)", actor.name),
                        email: &email,
                        email_verified_at: laravel::now(),
                        password: str::random(40),
                        role: Role::Support,
                        support_until: until,
                    })
                    .await?
                }
            };
            record_start(actor, &company, reason).await?;

            Ok(visitor)
        })
        .await?;
        record_start(actor, &company, reason).await?;

        Ok((company, visitor))
    })
    .await
}

/// End the visits of someone on the Tourkada team at every company, because they lost their access or their device.
pub async fn end_visits(person: u64) -> laravel::Result<()> {
    for company in Company::query().order_by(Company::id.asc()).get().await? {
        tenancy::within(Tenant::Company(company.id), async || {
            update!(User::query().filter(
                User::role.eq(Role::Support) & User::email.eq(visitor_email(person)) & User::support_until.gt(laravel::now())
            ) {
                support_until: laravel::now(),
            })
            .await?;

            Ok(())
        })
        .await?;
    }

    Ok(())
}

fn visitor_email(person: u64) -> String {
    format!("support-{person}@tourkada.invalid")
}

/// Use up the link that starts a visit, so it works only once.
pub async fn enter(id: u64, version: i32) -> laravel::Result<User> {
    db::transaction(async |_| {
        let mut visitor = User::query()
            .filter(User::id.eq(id) & User::role.eq(Role::Support))
            .lock_for_update()
            .first()
            .await?
            .filter(|visitor| visitor.is_active() && visitor.access_version == version)
            .or_abort(403)?;
        update!(visitor {
            access_version: version + 1
        })
        .await?;

        Ok(visitor)
    })
    .await
}

/// Both the company and the team keep a record of the visit.
async fn record_start(actor: &User, company: &Company, reason: &str) -> laravel::Result<()> {
    audit::changed(
        Some(actor),
        AuditAction::SupportVisitStarted,
        company,
        None,
        json!({ "reason": reason, "until": company.support_allowed_until }),
    )
    .await
}

/// Who from the Tourkada team is in this company's account now.
pub async fn visitors() -> laravel::Result<Vec<String>> {
    let visitors = User::query()
        .filter(User::role.eq(Role::Support) & User::support_until.gt(laravel::now().timestamp()))
        .order_by(User::name.asc())
        .get()
        .await?;

    Ok(visitors.into_iter().map(|visitor| visitor.name).collect())
}
