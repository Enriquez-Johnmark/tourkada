use laravel::db;
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::audit;
use crate::actions::staff::{self, Profile};
use crate::mail::StaffAlert;
use crate::models::{AuditAction, Company, CompanyStatus, Role, User};
use crate::tenancy::{self, Tenant};

/// Add a company and invite its first Admin, or do neither.
pub async fn open(actor: &User, name: &str, slug: &str, admin: Profile<'_>) -> laravel::Result<Company> {
    db::transaction(async |_| {
        let company = create!(Company { name: name, slug: slug }).await?;
        audit::created(Some(actor), AuditAction::CompanyCreated, &company).await?;

        tenancy::within(Tenant::Company(company.id), async || staff::invite(actor, admin).await).await?;

        Ok(company)
    })
    .await
}

/// Invite an Admin to a company, for when it has nobody left who can. Asking again sends a fresh link.
pub async fn invite_admin(actor: &User, company: &Company, name: &str, email: &str) -> laravel::Result<()> {
    tenancy::within(Tenant::Company(company.id), async || {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin) & User::email_verified_at.is_not_null() & User::suspended_at.is_null())
            .get()
            .await?;

        // One of them can invite and reset the others. A single one may have lost their phone (D-040)...
        if admins.len() > 1 {
            invalid!(email => "This company has Admins who can invite someone. Ask one of them.");
        }

        match User::first_where(User::email.eq(email)).await? {
            Some(user) if user.has_accepted_invitation() || !user.is_admin() => {
                invalid!(email => "Someone at this company already uses that email address.");
            }
            Some(user) => staff::resend_invitation(actor, user.id).await,
            None => {
                let role = Role::Admin;
                staff::invite(actor, Profile { name, email, role }).await?;

                Ok(())
            }
        }?;

        for admin in &admins {
            let alert = StaffAlert::about(
                &format!("Tourkada invited a new Admin, {email}"),
                "If nobody at your company asked for this, suspend the new account and tell us at once.",
                &[("Open your staff list".to_owned(), "/staff".to_owned())],
            )
            .await?;
            mail::to(admin).queue(alert).await?;
        }

        Ok(())
    })
    .await
}

pub async fn suspend(actor: &User, id: u64) -> laravel::Result<()> {
    transition(
        actor,
        id,
        AuditAction::CompanySuspended,
        CompanyStatus::Suspended,
        |status| status == CompanyStatus::Active,
    )
    .await
}

pub async fn reinstate(actor: &User, id: u64) -> laravel::Result<()> {
    transition(
        actor,
        id,
        AuditAction::CompanyReinstated,
        CompanyStatus::Active,
        |status| status == CompanyStatus::Suspended,
    )
    .await
}

pub async fn close(actor: &User, id: u64) -> laravel::Result<()> {
    transition(actor, id, AuditAction::CompanyClosed, CompanyStatus::Closed, |status| {
        status != CompanyStatus::Closed
    })
    .await
}

pub async fn reopen(actor: &User, id: u64) -> laravel::Result<()> {
    transition(
        actor,
        id,
        AuditAction::CompanyReopened,
        CompanyStatus::Active,
        |status| status == CompanyStatus::Closed,
    )
    .await
}

/// Lock a company until the surrounding transaction ends, so its history shows the values that were really replaced.
pub async fn lock(id: u64) -> laravel::Result<Company> {
    Company::query()
        .filter(Company::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn transition(
    actor: &User,
    id: u64,
    action: AuditAction,
    status: CompanyStatus,
    allowed: impl Fn(CompanyStatus) -> bool,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let before = lock(id).await?;

        if !allowed(before.status) {
            invalid!(status => "This company's status has already changed. Reload the page to see it.");
        }

        let mut company = before.clone();
        update!(company { status: status }).await?;

        audit::updated(actor, action, &before, &company).await
    })
    .await
}
