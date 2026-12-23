use laravel::context;
use laravel::head::{self, Head};
use laravel::http::{Next, middleware};
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::audit;
use crate::http::handlers::home;
use crate::models::CompanyStatus;
use crate::tenancy::{self, Site};

/// Serve the request from the company its web address names, and keep every other company's records out of reach.
#[middleware]
pub async fn enter_site(mut request: Request, next: Next) -> laravel::Result<Response> {
    let site = Site::from_host(&request.host()).await?;
    let tenant = site.tenant();

    if let Site::Company(company) = &site {
        let name = company.name.replace('%', "");
        head::merge(
            Head::new()
                .title_template(format!("%s · {name}"))
                .og_site_name(&company.name),
        );
    }

    request.extensions_mut().insert(site);

    tenancy::within(tenant, async || Ok(next.run(request).await)).await
}

/// The pages for customers, which the Tourkada team's own site doesn't have.
#[middleware]
pub async fn require_company_site(request: Request, next: Next) -> laravel::Result<Response> {
    match request.extension::<Site>() {
        Some(Site::Company(_)) => {
            context::add_hidden(audit::CUSTOMER, true);

            Ok(next.run(request).await)
        }
        _ if request.path() == "/" => Ok(redirect!(home::show).into_response()),
        _ => Err(laravel::abort(404)),
    }
}

/// Allow only addresses that lead to a working site.
#[middleware]
pub async fn require_open_site(request: Request, next: Next) -> laravel::Result<Response> {
    match request.extension::<Site>() {
        Some(Site::Company(company)) if company.status == CompanyStatus::Suspended => {
            let page = inertia::render("Paused", props! { "name" => &company.name });

            Ok((StatusCode::FORBIDDEN, page).into_response())
        }
        Some(Site::Company(_) | Site::Platform) => Ok(next.run(request).await),
        Some(Site::Unknown) if request.path() == "/" => {
            Ok(Redirect::to(format!("{}/sign-in", tenancy::front_door_url())).into_response())
        }
        Some(Site::FrontDoor | Site::Unknown) | None => Err(laravel::abort(404)),
    }
}
