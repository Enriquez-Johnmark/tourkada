use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};

use crate::actions::staff::{self, Profile};
use crate::models::{PortalPolicy, Role, User};
use crate::tenancy::Site;

#[laravel::query]
pub struct StaffFilters {
    #[default]
    search: String,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_staff), rules = Self::rules)]
pub struct StaffForm {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    role: Role,
}

impl StaffForm {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = if request.method() == "POST" {
            Rule::unique(User::email)
        } else {
            let user: User = request.bound().await?;
            Rule::unique(User::email).ignore(user.id)
        };

        // The site decides which roles exist: a company never has a team member, and the team has no other role...
        let role = match request.extension::<Site>() {
            Some(Site::Platform) => Rule::one_of([Role::PlatformAdmin]),
            _ => Rule::not_one_of([Role::PlatformAdmin, Role::Support]),
        };

        Ok(rules.field("email", [unique]).field("role", [role]))
    }

    fn profile(&self) -> Profile<'_> {
        Profile {
            name: &self.name,
            email: &self.email,
            role: self.role,
        }
    }
}

pub async fn index(Query(filters): Query<StaffFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let mut query = User::query().filter(User::role.ne(Role::Support));

    if !search.is_empty() {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }

    let staff = query
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .paginate(25)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "staff/Index",
        props! { "staff" => staff, "search" => search },
    ))
}

pub async fn create() -> Page {
    inertia::render("staff/Create", props! {})
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<StaffForm>,
) -> laravel::Result<Redirect> {
    let user = staff::invite(&actor, form.profile()).await?;
    inertia::flash("toast", format!("Invitation sent to {}.", user.email))?;

    Ok(redirect!(index))
}

pub async fn edit(user: User) -> laravel::Result<Page> {
    laravel::abort_unless(user.role != Role::Support, 404)?;

    Ok(inertia::render("staff/Edit", props! { "member" => user }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    Valid(form): Valid<StaffForm>,
) -> laravel::Result<Redirect> {
    staff::change(&actor, user.id, form.profile()).await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(edit, &user))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    staff::delete(&actor, user.id).await?;
    inertia::flash("toast", format!("{}'s account was deleted.", user.name))?;

    Ok(redirect!(index))
}
