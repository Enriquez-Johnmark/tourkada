use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Runs Tourkada itself and belongs to no company.
    PlatformAdmin,
    Admin,
    Manager,
    FieldStaff,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    /// Set once the person accepts their invitation, which proves they own the address.
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    pub role: Role,
    pub suspended_at: Option<Timestamp>,
    /// Raising this signs the person out everywhere and cancels their unused invitations.
    #[default]
    #[serde(skip)]
    pub access_version: i32,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }

    pub fn is_platform_admin(&self) -> bool {
        self.role == Role::PlatformAdmin
    }

    pub fn is_active(&self) -> bool {
        self.email_verified_at.is_some() && self.suspended_at.is_none()
    }

    pub fn has_accepted_invitation(&self) -> bool {
        self.email_verified_at.is_some()
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// What each role may do in the staff portal.
pub struct PortalPolicy;

#[policy]
impl PortalPolicy {
    pub fn manage_staff(user: &User) -> bool {
        user.is_active() && user.is_admin()
    }

    pub fn manage_company(user: &User) -> bool {
        user.is_active() && user.is_admin()
    }

    pub fn view_audit_log(user: &User) -> bool {
        user.is_active() && (user.is_admin() || user.is_platform_admin())
    }

    /// Add, suspend and close the companies that use Tourkada.
    pub fn manage_companies(user: &User) -> bool {
        user.is_active() && user.is_platform_admin()
    }

    /// Everyone at a company may run trips. `CheckInPolicy` decides which ones.
    pub fn run_trips(user: &User) -> bool {
        user.is_active() && !user.is_platform_admin()
    }

    pub fn manage_packages(user: &User) -> bool {
        user.is_active() && matches!(user.role, Role::Admin | Role::Manager)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Manager,
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Role::Admin))
    }

    /// Create this inside `tenancy::within(Tenant::Platform, ..)`.
    pub fn platform_admin(self) -> Self {
        self.state(|user, _| user.role(Role::PlatformAdmin))
    }

    pub fn field_staff(self) -> Self {
        self.state(|user, _| user.role(Role::FieldStaff))
    }

    pub fn invited(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn suspended(self) -> Self {
        self.state(|user, _| user.suspended_at(laravel::now()))
    }
}
