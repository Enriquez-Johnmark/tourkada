use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Runs Tourkada itself and belongs to no company.
    PlatformAdmin,
    Admin,
    Manager,
    FieldStaff,
    /// Someone outside the company who books for their own customers.
    Agent,
    /// Someone of the Tourkada team during a visit that an Admin allowed. They can do what a Manager can.
    Support,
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
    /// When a visit by the Tourkada team ends. Null for everyone else.
    pub support_until: Option<Timestamp>,
    /// Raising this signs the person out everywhere and cancels their unused invitations.
    #[default]
    #[serde(skip)]
    pub access_version: i32,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// What the person's authenticator app makes codes from.
    #[serde(skip)]
    pub two_step_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub recovery_codes: Option<Encrypted<Vec<String>>>,
    pub two_step_confirmed_at: Option<Timestamp>,
    /// The 30-second step of the last code they used, so that no code works twice.
    #[serde(skip)]
    pub two_step_used: Option<i64>,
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
        self.email_verified_at.is_some()
            && self.suspended_at.is_none()
            && self
                .support_until
                .is_none_or(|until| until > laravel::now().timestamp())
    }

    pub fn has_two_step(&self) -> bool {
        self.two_step_confirmed_at.is_some()
    }

    /// Admins and the Tourkada team can reach everything, so a password alone isn't enough.
    pub fn must_use_two_step(&self) -> bool {
        matches!(self.role, Role::Admin | Role::PlatformAdmin)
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
    /// A company's Admins manage its staff, and the Tourkada team manages itself.
    pub fn manage_staff(user: &User) -> bool {
        user.is_active() && (user.is_admin() || user.is_platform_admin())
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

    /// Everyone who works at a company may run trips. `CheckInPolicy` decides which ones.
    pub fn run_trips(user: &User) -> bool {
        user.is_active()
            && matches!(
                user.role,
                Role::Admin | Role::Manager | Role::Support | Role::FieldStaff
            )
    }

    pub fn book_as_agent(user: &User) -> bool {
        user.is_active() && user.role == Role::Agent
    }

    /// Managers do this for everyone. `require_own_booking` keeps agents to their own guests.
    pub fn edit_guests(user: &User) -> bool {
        user.is_active() && matches!(user.role, Role::Admin | Role::Manager | Role::Support | Role::Agent)
    }

    pub fn manage_packages(user: &User) -> bool {
        user.is_active() && matches!(user.role, Role::Admin | Role::Manager | Role::Support)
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
        self.with_two_step().state(|user, _| user.role(Role::Admin))
    }

    /// Create this inside `tenancy::within(Tenant::Platform, ..)`.
    pub fn platform_admin(self) -> Self {
        self.with_two_step().state(|user, _| user.role(Role::PlatformAdmin))
    }

    pub fn with_two_step(self) -> Self {
        self.state(|user, _| {
            user.two_step_secret("a-secret-only-for-tests")
                .two_step_confirmed_at(laravel::now())
        })
    }

    pub fn without_two_step(self) -> Self {
        self.state(|user, _| {
            user.two_step_secret(None::<Encrypted<String>>)
                .two_step_confirmed_at(None::<Timestamp>)
        })
    }

    pub fn field_staff(self) -> Self {
        self.state(|user, _| user.role(Role::FieldStaff))
    }

    pub fn agent(self) -> Self {
        self.state(|user, _| user.role(Role::Agent))
    }

    pub fn support(self) -> Self {
        self.state(|user, _| {
            user.role(Role::Support)
                .support_until(laravel::now().timestamp() + 24.hours())
        })
    }

    pub fn invited(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn suspended(self) -> Self {
        self.state(|user, _| user.suspended_at(laravel::now()))
    }
}
