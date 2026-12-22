use laravel::crypt;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::two_step;
use crate::http::middleware::ACCESS_VERSION;
use crate::models::User;
use crate::tenancy::{self, Site};

/// The secret someone is setting up, kept until they enter a first code from it.
const NEW_SECRET: &str = "two_step_new_secret";

#[laravel::input]
#[validate(authenticated)]
pub struct CodeForm {
    #[validate(required, max_length(20))]
    code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordForm {
    #[validate(required, current_password)]
    current_password: Password,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Page> {
    let setup = if user.has_two_step() {
        None
    } else {
        let secret = match session.get::<String>(NEW_SECRET) {
            Some(secret) => crypt::decrypt_string(&secret)?,
            None => {
                let secret = two_step::new_secret();
                session.put(NEW_SECRET, crypt::encrypt_string(&secret)?);
                secret
            }
        };
        let site = match request.extension::<Site>() {
            Some(Site::Company(_)) => tenancy::company().await?.name,
            _ => laravel::config().app.name.clone(),
        };

        Some(json!({
            "qr_code": two_step::qr_code(&secret, &site, &user.email)?,
            "key": two_step::setup_key(&secret),
        }))
    };

    Ok(inertia::render(
        "account/TwoStep",
        props! {
            "setup" => setup,
            "is_required" => user.must_use_two_step(),
            "codes_left" => two_step::remaining_codes(&user).len(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<CodeForm>,
) -> laravel::Result<Redirect> {
    let Some(secret) = session.get::<String>(NEW_SECRET) else {
        return Ok(redirect!(show));
    };
    let (user, codes) = two_step::enable(user.id, &crypt::decrypt_string(&secret)?, &form.code).await?;

    session.forget(NEW_SECRET);
    session.put(ACCESS_VERSION, user.access_version);
    inertia::flash("recovery_codes", codes)?;

    Ok(redirect!(show))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Valid(_): Valid<PasswordForm>,
) -> laravel::Result<Redirect> {
    two_step::disable(user.id).await?;
    inertia::flash("toast", "Two-step sign-in is off.")?;

    Ok(redirect!(show))
}
