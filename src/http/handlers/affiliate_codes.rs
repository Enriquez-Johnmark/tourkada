use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::{audit, discounts};
use crate::models::{AffiliateCode, AuditAction, Booking, Discount, DiscountKind, PortalPolicy, Role, User};
use crate::philippine_time;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewCodeForm {
    /// Empty for a promo code of the company itself.
    #[validate(exists(User::id), label = "agent")]
    agent_id: Option<u64>,
    #[transform(uppercase)]
    #[validate(
        required,
        regex(r"\A[A-Z0-9]{3,20}\z").message("Use 3 to 20 letters and numbers, without spaces."),
        unique(AffiliateCode::code).message("This code already exists.")
    )]
    code: String,
}

/// What can change later. A code that is printed on a flyer keeps its text and its agent.
#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct CodeForm {
    discount_kind: Option<DiscountKind>,
    #[validate(
        required_if(discount_kind, "percent"),
        prohibited_unless(discount_kind, "percent"),
        between(1, 100),
        label = "percentage"
    )]
    discount_percent: Option<i64>,
    #[validate(
        required_if(discount_kind, "fixed"),
        prohibited_unless(discount_kind, "fixed"),
        between(1, 100_000_000),
        label = "amount"
    )]
    discount_centavos: Option<i64>,
    #[validate(label = "first day")]
    starts_on: Option<Date>,
    #[validate(label = "last day")]
    ends_on: Option<Date>,
    #[validate(between(1, 100_000), label = "limit")]
    max_bookings: Option<i32>,
    #[validate(required)]
    is_active: bool,
}

impl CodeForm {
    fn discount(&self) -> Option<Discount> {
        discount(self.discount_kind?, self.discount_percent, self.discount_centavos)
    }
}

pub fn discount(kind: DiscountKind, percent: Option<i64>, centavos: Option<i64>) -> Option<Discount> {
    let amount = match kind {
        DiscountKind::Percent => percent?,
        DiscountKind::Fixed => centavos?,
    };

    Some(Discount { kind, amount })
}

pub async fn index() -> laravel::Result<Page> {
    let codes = AffiliateCode::query()
        .with(AffiliateCode::agent)
        .with_count(AffiliateCode::bookings)
        .order_by(AffiliateCode::is_active.desc())
        .order_by(AffiliateCode::code.asc())
        .paginate(25)
        .await?;

    let limited: Vec<u64> = codes
        .items()
        .iter()
        .filter(|code| code.max_bookings.is_some())
        .map(|code| code.id)
        .collect();

    Ok(inertia::render(
        "affiliate-codes/Index",
        props! { "codes" => codes, "discounted" => discounts::bookings_with(&limited).await?, "today" => philippine_time::today()? },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let agents = User::query()
        .filter(User::role.eq(Role::Agent) & User::suspended_at.is_null())
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .get()
        .await?;
    let agents: Vec<Value> = agents
        .iter()
        .map(|agent| json!({ "id": agent.id, "name": agent.name }))
        .collect();

    Ok(inertia::render("affiliate-codes/Create", props! { "agents" => agents }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(new): Valid<NewCodeForm>,
) -> laravel::Result<Redirect> {
    let agent = match new.agent_id {
        Some(id) => Some(User::find_or_fail(id).await?),
        None => None,
    };

    if agent
        .as_ref()
        .is_some_and(|agent| agent.role != Role::Agent || agent.suspended_at.is_some())
    {
        invalid!(agent_id => "Choose an agent who isn't suspended.");
    }

    let code = db::transaction(async |_| {
        let code = create!(AffiliateCode {
            agent_id: agent.as_ref().map(|agent| agent.id),
            code: &new.code,
        })
        .await?;
        audit::changed(
            Some(&actor),
            AuditAction::AffiliateCodeCreated,
            &code,
            None,
            json!({ "agent": agent.as_ref().map(|agent| &agent.name) }),
        )
        .await?;

        Ok(code)
    })
    .await?;
    inertia::flash(
        "toast",
        match &agent {
            Some(_) => format!("{} works now. Choose its discount, if it has one.", code.code),
            None => format!("Choose the discount of {}. It works from then on.", code.code),
        },
    )?;

    Ok(redirect!(edit, &code))
}

pub async fn edit(mut affiliate_code: AffiliateCode) -> laravel::Result<Page> {
    affiliate_code.load(AffiliateCode::agent).await?;
    let is_used = is_used(&affiliate_code).await?;
    let discounted = discounts::bookings_with(&[affiliate_code.id]).await?;

    Ok(inertia::render(
        "affiliate-codes/Edit",
        props! { "code" => affiliate_code, "is_used" => is_used, "discounted" => discounted.values().sum::<i64>() },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    affiliate_code: AffiliateCode,
    Valid(form): Valid<CodeForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let before = lock(affiliate_code.id).await?;

        // The rule for this refuses a last day without a first one...
        if let (Some(first), Some(last)) = (form.starts_on, form.ends_on)
            && last < first
        {
            invalid!(ends_on => "The last day can't be before the first day.");
        }

        if before.agent_id.is_none() && form.discount().is_none() {
            invalid!(discount_kind => "A promo code needs a discount. To stop it, turn it off below.");
        }

        let mut code = before.clone();
        update!(code {
            discount: form.discount(),
            starts_on: form.starts_on,
            ends_on: form.ends_on,
            max_bookings: form.discount().and(form.max_bookings),
            is_active: form.is_active,
        })
        .await?;

        audit::updated(&actor, AuditAction::AffiliateCodeUpdated, &before, &code).await
    })
    .await?;
    inertia::flash(
        "toast",
        "Changes saved. Bookings that already used the code keep their price.",
    )?;

    Ok(redirect!(index))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    affiliate_code: AffiliateCode,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let code = lock(affiliate_code.id).await?;

        if is_used(&code).await? {
            invalid!(status => "Bookings used this code, so it stays. Turn it off instead.");
        }

        audit::deleted(&actor, AuditAction::AffiliateCodeDeleted, &code).await?;

        code.delete().await
    })
    .await?;
    inertia::flash("toast", format!("{} was deleted.", affiliate_code.code))?;

    Ok(redirect!(index))
}

async fn lock(id: u64) -> laravel::Result<AffiliateCode> {
    AffiliateCode::query()
        .filter(AffiliateCode::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn is_used(code: &AffiliateCode) -> laravel::Result<bool> {
    Booking::query()
        .filter(Booking::affiliate_code_id.eq(code.id))
        .exists()
        .await
}
