use laravel::auth::RememberToken;
use laravel::db;
use laravel::hash::Password;
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::actions::{audit, support, two_step};
use crate::mail::StaffInvitation;
use crate::models::{AffiliateCode, AuditAction, Booking, Role, User};

pub struct Profile<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub role: Role,
}

pub async fn invite(actor: &User, profile: Profile<'_>) -> laravel::Result<User> {
    db::transaction(async |_| {
        let user = create!(User {
            name: profile.name,
            email: profile.email,
            role: profile.role,
            // Nobody knows this password. The invitation asks the person to choose their own...
            password: laravel::str::random(40),
        })
        .await?;

        audit::created(Some(actor), AuditAction::StaffInvited, &user).await?;
        send_invitation(&user).await?;

        Ok(user)
    })
    .await
}

pub async fn resend_invitation(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut user = lock(id).await?;

        if user.has_accepted_invitation() {
            invalid!(staff => "This person has already accepted their invitation.");
        }

        if user.suspended_at.is_some() {
            invalid!(staff => "Reinstate this person before inviting them again.");
        }

        end_sessions(&mut user).await?;
        audit::event(actor, AuditAction::StaffInvitationResent, &user).await?;

        send_invitation(&user).await
    })
    .await
}

/// Set the person's first password. Fails when the invitation was used, replaced or cancelled.
pub async fn accept_invitation(id: u64, version: i32, password: &Password) -> laravel::Result<User> {
    db::transaction(async |_| {
        let mut user = lock(id).await?;
        laravel::abort_unless(is_invitation_open(&user, version), 403)?;

        let before = user.clone();
        update!(user {
            password: password,
            email_verified_at: laravel::now(),
        })
        .await?;

        audit::updated(&before, AuditAction::InvitationAccepted, &before, &user).await?;

        Ok(user)
    })
    .await
}

pub fn is_invitation_open(user: &User, version: i32) -> bool {
    !user.has_accepted_invitation() && user.suspended_at.is_none() && user.access_version == version
}

pub async fn change(actor: &User, id: u64, profile: Profile<'_>) -> laravel::Result<User> {
    db::transaction(async |_| {
        let admins = lock_active_admins().await?;
        let before = lock(id).await?;

        if before.is_admin() && profile.role != Role::Admin {
            guard_admin_loss(actor, &before, &admins, "role", "change your own role")?;
        }

        let mut user = before.clone();
        update!(user {
            name: profile.name,
            email: profile.email,
            role: profile.role,
        })
        .await?;

        // An invitation sent to a mistyped address must stop working once the address is corrected...
        if before.email != user.email {
            end_sessions(&mut user).await?;
        }

        audit::updated(actor, AuditAction::StaffUpdated, &before, &user).await?;

        Ok(user)
    })
    .await
}

/// Change your own name. An Admin changes the rest, because it decides what you can reach.
pub async fn rename(user: &User, name: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let before = lock(user.id).await?;
        let mut user = before.clone();
        update!(user { name: name }).await?;

        audit::updated(&before, AuditAction::StaffUpdated, &before, &user).await
    })
    .await
}

pub async fn suspend(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let admins = lock_active_admins().await?;
        let before = lock(id).await?;
        guard_admin_loss(actor, &before, &admins, "staff", "suspend your own account")?;

        if before.suspended_at.is_some() {
            return Ok(());
        }

        let mut user = before.clone();
        update!(user {
            suspended_at: laravel::now()
        })
        .await?;
        end_sessions(&mut user).await?;

        audit::updated(actor, AuditAction::StaffSuspended, &before, &user).await
    })
    .await
}

pub async fn reinstate(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let before = lock(id).await?;
        let mut user = before.clone();
        update!(user {
            suspended_at: None::<Timestamp>
        })
        .await?;

        audit::updated(actor, AuditAction::StaffReinstated, &before, &user).await
    })
    .await
}

pub async fn sign_out_everywhere(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut user = lock(id).await?;
        end_sessions(&mut user).await?;

        audit::event(actor, AuditAction::StaffSignedOut, &user).await
    })
    .await
}

/// Let someone who lost their phone sign in with only a password. An Admin has to set it up again straight away.
pub async fn reset_two_step(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        if actor.id == id {
            invalid!(staff => format!("You can't reset your own two-step sign-in. Ask {}.", someone_else(actor)));
        }

        let mut user = lock(id).await?;

        if !user.has_two_step() {
            return Ok(());
        }

        two_step::clear(&mut user).await?;
        end_sessions(&mut user).await?;

        audit::event(actor, AuditAction::StaffTwoStepReset, &user).await
    })
    .await
}

pub async fn delete(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let admins = lock_active_admins().await?;
        let user = lock(id).await?;
        guard_admin_loss(actor, &user, &admins, "staff", "delete your own account")?;

        let brought = Booking::query().filter(Booking::agent_id.eq(user.id)).exists().await?;

        if brought
            || AffiliateCode::query()
                .filter(AffiliateCode::agent_id.eq(user.id))
                .exists()
                .await?
        {
            invalid!(staff => format!(
                "{} brought bookings or has a code, so their account stays. Suspend it instead.",
                user.name
            ));
        }

        if user.is_platform_admin() {
            support::end_visits(user.id).await?;
        }

        audit::deleted(actor, AuditAction::StaffDeleted, &user).await?;
        user.delete().await?;

        Ok(())
    })
    .await
}

/// The active people who manage staff here: a company's Admins, or the Tourkada team on its own site. Locking all of
/// them in the same order stops two from removing each other at the same moment.
async fn lock_active_admins() -> laravel::Result<Vec<u64>> {
    let admins = User::query()
        .filter(User::role.is_in([Role::Admin, Role::PlatformAdmin]))
        .filter(User::email_verified_at.is_not_null())
        .filter(User::suspended_at.is_null())
        .order_by(User::id.asc())
        .lock_for_update()
        .get()
        .await?;

    Ok(admins.into_iter().map(|admin| admin.id).collect())
}

fn guard_admin_loss(
    actor: &User,
    target: &User,
    admins: &[u64],
    field: &'static str,
    own_action: &str,
) -> laravel::Result<()> {
    if actor.id == target.id {
        invalid!(field.to_owned() => format!("You can't {own_action}. Ask {}.", someone_else(actor)));
    }

    // The actor may have lost Admin access while this request waited for the lock...
    laravel::abort_unless(admins.contains(&actor.id), 403)?;

    if admins == [target.id] {
        invalid!(field.to_owned() => "Nobody else here can manage staff.");
    }

    Ok(())
}

fn someone_else(actor: &User) -> &'static str {
    if actor.is_platform_admin() {
        "someone else on the team"
    } else {
        "another Admin"
    }
}

/// End every session of this person, and every visit of theirs when they are on the Tourkada team.
pub async fn end_sessions(user: &mut User) -> laravel::Result<()> {
    update!(user {
        access_version += 1,
        remember_token: None::<RememberToken>,
    })
    .await?;

    if user.is_platform_admin() {
        support::end_visits(user.id).await?;
    }

    Ok(())
}

async fn send_invitation(user: &User) -> laravel::Result<()> {
    mail::to(user).queue(StaffInvitation::to(user).await?).await?;

    Ok(())
}

async fn lock(id: u64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id) & User::role.ne(Role::Support))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}
