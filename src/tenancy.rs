use laravel::db;
use laravel::prelude::*;

use crate::config::tenancy::Tenancy;
use crate::models::{Company, CompanyStatus};

/// The site for the people who run Tourkada, such as `admin.tourkada.com`.
/// The team's own site, in the same place as a company's web address.
pub const PLATFORM_LABEL: &str = "admin";

/// Addresses a company can't take, because we use them or might want to.
pub const RESERVED_LABELS: [&str; 22] = [
    PLATFORM_LABEL,
    "account",
    "api",
    "app",
    "assets",
    "billing",
    "blog",
    "cdn",
    "demo",
    "docs",
    "help",
    "login",
    "mail",
    "portal",
    "secure",
    "static",
    "status",
    "support",
    "test",
    "tourkada",
    "webmail",
    "www",
];

/// Whose records the database lets the current work see and change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tenant {
    Company(u64),
    /// Every company's details and the platform team, but no company's staff or business records.
    Platform,
    Nobody,
}

/// What the request's web address leads to.
#[derive(Clone, Debug)]
pub enum Site {
    /// The bare domain, with Tourkada's own website and a way to find a company.
    FrontDoor,
    Platform,
    Company(Box<Company>),
    Unknown,
}

impl Tenant {
    fn setting(self) -> String {
        match self {
            Self::Company(id) => id.to_string(),
            Self::Platform => "platform".to_owned(),
            Self::Nobody => "nobody".to_owned(),
        }
    }
}

impl Site {
    pub async fn from_host(host: &str) -> laravel::Result<Self> {
        let host = host.to_lowercase();
        let domain = domain();

        if host == domain {
            return Ok(Self::FrontDoor);
        }

        match host.strip_suffix(&domain).and_then(|prefix| prefix.strip_suffix('.')) {
            Some(PLATFORM_LABEL) => Ok(Self::Platform),
            Some(slug) => Ok(find_company(slug)
                .await?
                .map_or(Self::Unknown, |company| Self::Company(Box::new(company)))),
            None => Ok(Self::Unknown),
        }
    }

    pub fn tenant(&self) -> Tenant {
        match self {
            Self::Company(company) => Tenant::Company(company.id),
            Self::Platform => Tenant::Platform,
            Self::FrontDoor | Self::Unknown => Tenant::Nobody,
        }
    }
}

/// Run `work` in a transaction that can reach only the tenant's records.
///
/// PostgreSQL enforces this through row policies, so a query that forgets to filter by company still can't read or
/// change another company's rows. Code that runs outside a request, such as a job, must call this itself.
pub async fn within<T>(tenant: Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    // On the heap. Every request runs in here, sometimes twice, and a test's thread has a small stack...
    Box::pin(db::transaction(async |_| {
        let role = db::query!("SELECT current_setting('role')").scalar::<String>().await?;
        let setting = db::query!("SELECT coalesce(current_setting('app.tenant', true), '')")
            .scalar::<String>()
            .await?;

        switch("tourkada_app", &tenant.setting()).await?;
        let value = Box::pin(work()).await?;
        // When `work` fails, rolling back restores these instead...
        switch(&role.unwrap_or_default(), &setting.unwrap_or_default()).await?;

        Ok(value)
    }))
    .await
}

async fn switch(role: &str, setting: &str) -> laravel::Result<()> {
    db::query!("SELECT set_config('role', {role}::text, true), set_config('app.tenant', {setting}::text, true)")
        .select_one()
        .await?;

    Ok(())
}

/// Make a test's own records belong to a company, without limiting what the test can read.
#[doc(hidden)]
pub async fn assume(company: &Company) -> laravel::Result<()> {
    switch("none", &Tenant::Company(company.id).setting()).await
}

/// The company whose records the current work can reach.
pub async fn company() -> laravel::Result<Company> {
    Company::query()
        .filter(db::raw!("id = current_company_id()"))
        .first()
        .await?
        .or_abort(404)
}

pub async fn find_company(slug: &str) -> laravel::Result<Option<Company>> {
    within(Tenant::Platform, async || {
        Company::query()
            .filter(Company::slug.eq(slug))
            .filter(Company::status.ne(CompanyStatus::Closed))
            .first()
            .await
    })
    .await
}

/// Do scheduled work for each company that is open. One company's error is reported and doesn't stop the others.
pub async fn for_each_open_company(work: impl AsyncFn(u64) -> laravel::Result<()>) -> laravel::Result<()> {
    let companies = within(Tenant::Platform, async || {
        Company::query()
            .filter(Company::status.eq(CompanyStatus::Active))
            .order_by(Company::id.asc())
            .get()
            .await
    })
    .await?;

    for company in companies {
        if let Err(error) = work(company.id).await {
            laravel::report(error.context(format!("scheduled work for company {}", company.id)));
        }
    }

    Ok(())
}

pub fn domain() -> String {
    Tenancy::domain(&laravel::config())
}

/// The start of every link to a company's site, such as `https://red-carabao.tourkada.com`.
pub fn company_url(slug: &str) -> String {
    url(&format!("{slug}.{}", domain()))
}

pub fn front_door_url() -> String {
    url(&domain())
}

fn url(host: &str) -> String {
    let address = &laravel::config().app.url;
    let scheme = if address.starts_with("https://") {
        "https"
    } else {
        "http"
    };
    let port = address
        .rsplit_once(':')
        .map(|(_, port)| port.trim_end_matches('/'))
        .filter(|port| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
        .map(|port| format!(":{port}"))
        .unwrap_or_default();

    format!("{scheme}://{host}{port}")
}
