use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};
use serde_json::json;

use crate::actions::staff::Profile;
use crate::actions::{self, support};
use crate::models::{Company, CompanyStatus, PortalPolicy, Role, User};
use crate::tenancy::{self, Tenant};

#[laravel::query]
pub struct CompanyFilters {
    status: Option<CompanyStatus>,
    #[default]
    search: String,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_companies), rules = Self::rules)]
pub struct CompanyForm {
    #[validate(required, max_length(150), label = "company name")]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required,
        min_length(3),
        max_length(40),
        unique(Company::slug).message("Another company already uses this address."),
        label = "web address"
    )]
    slug: String,
    #[validate(required, max_length(255), label = "Admin's name")]
    admin_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), label = "Admin's email")]
    admin_email: String,
}

impl CompanyForm {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field(
            "slug",
            [
                Rule::regex("^[a-z0-9]+(-[a-z0-9]+)*$")?
                    .message("Use only letters, numbers and single dashes between them."),
                Rule::not_one_of(tenancy::RESERVED_LABELS)
                    .message("Tourkada keeps this address for itself. Choose another one."),
            ],
        ))
    }
}

pub async fn index(Query(filters): Query<CompanyFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();

    let mut query = match filters.status {
        Some(status) => Company::query().filter(Company::status.eq(status)),
        None => Company::query().filter(Company::status.ne(CompanyStatus::Closed)),
    };

    if !search.is_empty() {
        query = query.filter(Company::name.contains(search) | Company::slug.contains(search));
    }

    let companies = query
        .order_by(Company::name.asc())
        .order_by(Company::id.asc())
        .paginate(25)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "companies/Index",
        props! {
            "companies" => companies,
            "status" => filters.status,
            "search" => search,
            "domain" => tenancy::domain(),
        },
    ))
}

pub async fn create() -> Page {
    inertia::render("companies/Create", props! { "domain" => tenancy::domain() })
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<CompanyForm>,
) -> laravel::Result<Redirect> {
    let admin = Profile {
        name: &form.admin_name,
        email: &form.admin_email,
        role: Role::Admin,
    };
    let company = actions::companies::open(&actor, &form.name, &form.slug, admin).await?;
    inertia::flash(
        "toast",
        format!("{} is ready. Invitation sent to {}.", company.name, form.admin_email),
    )?;

    Ok(redirect!(show, &company))
}

/// The platform team sees who can manage the company, and none of its business records.
pub async fn show(company: Company) -> laravel::Result<Page> {
    let admins = tenancy::within(Tenant::Company(company.id), async || {
        User::query()
            .filter(User::role.eq(Role::Admin))
            .order_by(User::name.asc())
            .get()
            .await
    })
    .await?;
    let admins: Vec<_> = admins
        .iter()
        .map(|admin| {
            json!({
                "id": admin.id,
                "name": admin.name,
                "email": admin.email,
                "email_verified_at": admin.email_verified_at,
                "suspended_at": admin.suspended_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "companies/Show",
        props! { "url" => tenancy::company_url(&company.slug), "support_until" => support::open_until(&company), "company" => company, "admins" => admins },
    ))
}
