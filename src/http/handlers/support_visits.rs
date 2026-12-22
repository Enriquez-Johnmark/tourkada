use laravel::auth::Auth;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::url;

use crate::actions;
use crate::http::handlers::home;
use crate::http::middleware::ACCESS_VERSION;
use crate::models::{Company, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_companies))]
pub struct VisitForm {
    #[validate(required, max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    company: Company,
    Valid(form): Valid<VisitForm>,
) -> laravel::Result<HttpResponse> {
    let (company, visitor) = actions::support::start_visit(&actor, company.id, &form.reason).await?;

    inertia::location(url::temporary_signed_route(
        show,
        1.minute(),
        (&company.slug, visitor.id, visitor.access_version),
    )?)
}

/// Continue on the company's own site, where the team member isn't signed in yet.
pub async fn show(
    auth: Auth<User>,
    session: Session,
    Params((_, id, version)): Params<(String, u64, i32)>,
) -> laravel::Result<Redirect> {
    let visitor = actions::support::enter(id, version).await?;

    auth.login(&visitor).await?;
    session.put(ACCESS_VERSION, visitor.access_version);

    Ok(redirect!(home::show))
}
