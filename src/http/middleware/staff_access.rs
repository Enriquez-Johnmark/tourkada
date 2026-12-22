use laravel::auth::Auth;
use laravel::context;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::audit;
use crate::http::handlers::{sessions, two_step};
use crate::models::{Booking, PortalPolicy, Role, User};

pub const ACCESS_VERSION: &str = "access_version";

/// Keep the visitor's address for audit entries written later in the request.
#[middleware]
pub async fn remember_ip_address(request: Request, next: Next) -> Response {
    context::add_hidden(audit::IP_ADDRESS, request.ip().to_string());

    next.run(request).await
}

/// Sign out anyone who was suspended or signed out by an Admin since this session began.
#[middleware]
pub async fn end_revoked_sessions(
    auth: Auth<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };

    // A session restored by a "remember me" cookie has no version yet. Revoking access replaces that cookie's token...
    let version = session.get::<i32>(ACCESS_VERSION).unwrap_or(user.access_version);

    if !user.is_active() || version != user.access_version {
        auth.logout_current_device().await?;

        return Ok(redirect!(sessions::create)
            .with("status", "You've been signed out. Please sign in again.")
            .into_response());
    }

    session.put(ACCESS_VERSION, version);

    Ok(next.run(request).await)
}

/// Send people whose role needs two-step sign-in to set it up before anything else.
#[middleware]
pub async fn require_two_step(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;

    if user.must_use_two_step() && !user.has_two_step() {
        return Ok(redirect!(two_step::show).into_response());
    }

    Ok(next.run(request).await)
}

/// Keep a visiting team member away from account pages, where they could take the name of someone at the company.
#[middleware]
pub async fn require_own_account(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    laravel::abort_unless(user.role != Role::Support, 403)?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(PortalPolicy::manage_company, ()).await?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_company_staff(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(PortalPolicy::run_trips, ()).await?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_agent(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(PortalPolicy::book_as_agent, ()).await?;

    Ok(next.run(request).await)
}

/// Answer an agent about someone else's booking as if it didn't exist.
#[middleware]
pub async fn require_own_booking(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    let booking: Booking = request.bound().await?;
    laravel::abort_unless(booking.agent_id == Some(user.id), 404)?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_manager(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(PortalPolicy::manage_packages, ()).await?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_staff_manager(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(PortalPolicy::manage_staff, ()).await?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_auditor(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(PortalPolicy::view_audit_log, ()).await?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_platform_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    user.authorize(PortalPolicy::manage_companies, ()).await?;

    Ok(next.run(request).await)
}
