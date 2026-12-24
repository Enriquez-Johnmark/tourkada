use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::payment_ways::{self, WayDetails};
use crate::actions::{self, atomically, audit, online_payments};
use crate::models::{AuditAction, Company, PaymentWay, PortalPolicy, ReportPhoto, User};
use crate::{pictures, tenancy};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct PaymentWayForm {
    #[validate(required, max_length(60), label = "name")]
    name: String,
    #[validate(max_length(120), label = "account name")]
    account_name: Option<String>,
    #[validate(max_length(60), label = "account number")]
    account_number: Option<String>,
    #[validate(max_length(500), label = "note")]
    instructions: Option<String>,
    /// The picture that a banking app scans. Without a new one, the saved one stays unless `removes_code` is set.
    #[validate(mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    code: Option<UploadedFile>,
    #[serde(default)]
    removes_code: bool,
}

impl PaymentWayForm {
    async fn read(self) -> laravel::Result<(WayDetails, Option<ReportPhoto>)> {
        let has_code = self.code.is_some();
        let code = photo("code", self.code.as_ref()).await?;

        if self.account_number.is_none() && self.instructions.is_none() && !has_code {
            invalid!(account_number => "Add the number that guests send the money to.");
        }

        Ok((
            WayDetails {
                name: self.name,
                account_name: self.account_name,
                account_number: self.account_number,
                instructions: self.instructions,
            },
            code,
        ))
    }
}

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct BalanceForm {
    #[validate(required, between(0, 365), label = "days")]
    balance_due_days: i32,
}

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct RefundLimitForm {
    /// Nothing lets Managers give back any amount.
    #[validate(between(0, 10_000_000_000), label = "amount")]
    refund_limit_centavos: Option<i64>,
}

pub async fn index() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let ways = PaymentWay::query().order_by(PaymentWay::id.asc()).get().await?;

    Ok(inertia::render(
        "settings/Payments",
        props! {
            "account" => online_payments::account().await?,
            "ways" => ways.iter().map(shown).collect::<Vec<Value>>(),
            "balance_due_days" => company.balance_due_days,
            "refund_limit_centavos" => company.refund_limit_centavos,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<PaymentWayForm>,
) -> laravel::Result<Redirect> {
    let (details, code) = form.read().await?;
    payment_ways::add(&actor, details, code).await?;
    inertia::flash("toast", "Added. Guests see it when they pay.")?;

    Ok(redirect!(index))
}

pub async fn edit(way: PaymentWay) -> Page {
    inertia::render("settings/PaymentWay", props! { "way" => shown(&way) })
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    way: PaymentWay,
    Valid(form): Valid<PaymentWayForm>,
) -> laravel::Result<Redirect> {
    let removes_code = form.removes_code;
    let (details, code) = form.read().await?;
    payment_ways::change(&actor, way.id, details, code, removes_code).await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(index))
}

/// When guests have to pay everything. Bookings that exist keep the day they were sold with.
pub async fn update_balance(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<BalanceForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Saved. New bookings follow it.")?;

    Ok(redirect!(index))
}

pub async fn update_refund_limit(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<RefundLimitForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;
    inertia::flash("toast", "Saved.")?;

    Ok(redirect!(index))
}

/// Keep an uploaded picture, or say that it can't be read.
pub async fn photo(field: &str, file: Option<&UploadedFile>) -> laravel::Result<Option<ReportPhoto>> {
    let Some(file) = file else {
        return Ok(None);
    };

    match pictures::store_photo(file).await? {
        Some(photo) => Ok(Some(ReportPhoto {
            name: photo.name,
            width: photo.width,
        })),
        None => invalid!(field.to_owned() => pictures::UNREADABLE),
    }
}

/// A way to pay, with the address of its picture.
pub fn shown(way: &PaymentWay) -> Value {
    json!({
        "id": way.id,
        "name": way.name,
        "account_name": way.account_name,
        "account_number": way.account_number,
        "instructions": way.instructions,
        "code": way.code.as_ref().and_then(|code| code.files().pop()),
        "retired_at": way.retired_at,
    })
}
