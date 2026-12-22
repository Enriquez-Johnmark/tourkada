use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::home;
use crate::http::middleware::ACCESS_VERSION;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct AcceptInvitation {
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn show(Params((_, id, version)): Params<(String, u64, i32)>, request: Request) -> laravel::Result<Page> {
    let user = User::find(id).await?.or_abort(403)?;
    laravel::abort_unless(actions::staff::is_invitation_open(&user, version), 403)?;

    Ok(inertia::render(
        "auth/AcceptInvitation",
        props! { "name" => user.name, "email" => user.email, "action" => request.full_url() },
    ))
}

pub async fn update(
    auth: Auth<User>,
    session: Session,
    Params((_, id, version)): Params<(String, u64, i32)>,
    Valid(form): Valid<AcceptInvitation>,
) -> laravel::Result<Redirect> {
    let user = actions::staff::accept_invitation(id, version, &form.password).await?;

    auth.login(&user).await?;
    session.put(ACCESS_VERSION, user.access_version);

    Ok(redirect!(home::show))
}
