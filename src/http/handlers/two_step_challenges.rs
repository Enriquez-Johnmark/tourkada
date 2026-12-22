use laravel::auth::Auth;
use laravel::context;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::actions::{audit, two_step};
use crate::http::handlers::{home, sessions};
use crate::http::middleware::ACCESS_VERSION;
use crate::models::{AuditAction, User};

const PENDING: &str = "two_step_pending";
/// Where `Redirect::intended` sends people after they sign in.
const INTENDED: &str = "url.intended";
const MINUTES_TO_ANSWER: i64 = 10;

/// Set while the second step signs someone in, so the audit log records one sign-in and not two.
pub const PASSED: &str = "two_step_passed";

/// Someone who entered the right password and still has to enter a code. They aren't signed in.
#[derive(Serialize, Deserialize)]
struct Pending {
    user_id: u64,
    access_version: i32,
    remember: bool,
    until: Timestamp,
}

/// Undo the sign-in that the password started, and remember who has to enter a code.
pub async fn ask(auth: &Auth<User>, session: &Session, user: &User, remember: bool) -> laravel::Result<Redirect> {
    let intended = session.get::<String>(INTENDED);
    auth.logout_current_device().await?;

    if let Some(url) = intended {
        session.put(INTENDED, url);
    }

    session.put(
        PENDING,
        Pending {
            user_id: user.id,
            access_version: user.access_version,
            remember,
            until: laravel::now().timestamp() + MINUTES_TO_ANSWER.minutes(),
        },
    );

    Ok(redirect!(create))
}

#[laravel::input]
#[validate(anyone)]
pub struct ChallengeForm {
    #[validate(required, max_length(20))]
    code: String,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if pending(&session).await?.is_none() {
        return Ok(redirect!(sessions::create).into_response());
    }

    Ok(inertia::render("auth/TwoStep", props! {}).into_response())
}

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<ChallengeForm>) -> laravel::Result<Redirect> {
    let Some((pending, user)) = pending(&session).await? else {
        return Ok(redirect!(sessions::create).with("status", "That took too long. Please sign in again."));
    };

    // Counted for the person and not the address, because someone with their password could guess from anywhere...
    for (key, limit) in [
        (format!("two-step-minute:{}", user.id), Limit::per_minute(5)),
        (format!("two-step-hour:{}", user.id), Limit::per_hour(20)),
    ] {
        if let Err(blocked) = rate_limit::attempt(&key, limit).await? {
            audit::access(AuditAction::LoginThrottled, None, &user.email).await?;
            invalid!(code => format!("Too many wrong codes. Try again in {} seconds.", blocked.retry_after().as_secs()));
        }
    }

    let Some(user) = two_step::redeem(user.id, &form.code).await? else {
        audit::access(AuditAction::TwoStepFailed, None, &user.email).await?;
        invalid!(code => "That code isn't right, or it was used before. Wait for the next one.");
    };

    session.forget(PENDING);
    context::add_hidden(PASSED, true);
    auth.login(&user).remember(pending.remember).await?;
    session.put(ACCESS_VERSION, user.access_version);

    Ok(Redirect::intended(home::show, ()))
}

/// The person this browser is waiting for, unless they took too long or lost their access in the meantime.
async fn pending(session: &Session) -> laravel::Result<Option<(Pending, User)>> {
    let Some(pending) = session.get::<Pending>(PENDING) else {
        return Ok(None);
    };
    let user = User::find(pending.user_id).await?.filter(|user| {
        user.is_active() && user.access_version == pending.access_version && pending.until > laravel::now().timestamp()
    });

    Ok(user.map(|user| (pending, user)))
}
