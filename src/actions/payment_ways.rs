use laravel::db::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::actions::{atomically, audit, payments};
use crate::models::{AuditAction, PaymentWay, ReportPhoto, User};
use crate::pictures;

pub struct WayDetails {
    pub name: String,
    pub account_name: Option<String>,
    pub account_number: Option<String>,
    pub instructions: Option<String>,
}

pub async fn add(actor: &User, new: WayDetails, code: Option<ReportPhoto>) -> laravel::Result<()> {
    atomically(async || {
        refuse_taken(&new.name, None).await?;
        let way = create!(PaymentWay {
            name: new.name,
            account_name: new.account_name,
            account_number: new.account_number,
            instructions: new.instructions,
            code: code.map(Json),
        })
        .await?;

        audit::created(Some(actor), AuditAction::PaymentWayAdded, &way).await
    })
    .await
}

/// Without a new picture, the one it has stays unless `removes_code` is set.
pub async fn change(
    actor: &User,
    id: u64,
    new: WayDetails,
    code: Option<ReportPhoto>,
    removes_code: bool,
) -> laravel::Result<()> {
    atomically(async || {
        let before = lock(id).await?;
        refuse_taken(&new.name, Some(id)).await?;
        let old = before.code.as_deref().cloned();
        let is_replaced = code.is_some() || removes_code;
        let code = code.or(old.clone().filter(|_| !removes_code));
        let mut after = before.clone();
        update!(after {
            name: new.name,
            account_name: new.account_name,
            account_number: new.account_number,
            instructions: new.instructions,
            code: code.map(Json),
        })
        .await?;

        if is_replaced && let Some(old) = old {
            pictures::delete(old.files()).await?;
        }

        audit::updated(actor, AuditAction::PaymentWayUpdated, &before, &after).await
    })
    .await
}

/// Stop showing it to guests, or show it again. Payments that came in that way keep its name.
pub async fn retire(actor: &User, id: u64, retired_at: Option<Timestamp>) -> laravel::Result<()> {
    atomically(async || {
        let before = lock(id).await?;

        if before.retired_at.is_some() == retired_at.is_some() {
            return Ok(());
        }

        let mut after = before.clone();
        update!(after { retired_at: retired_at }).await?;
        let action = match retired_at {
            Some(_) => AuditAction::PaymentWayRetired,
            None => AuditAction::PaymentWayReturned,
        };

        audit::updated(actor, action, &before, &after).await
    })
    .await
}

async fn lock(id: u64) -> laravel::Result<PaymentWay> {
    PaymentWay::query()
        .filter(PaymentWay::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn refuse_taken(name: &str, except: Option<u64>) -> laravel::Result<()> {
    let wanted = name.to_lowercase();
    let is_taken = PaymentWay::query()
        .get()
        .await?
        .iter()
        .any(|way| Some(way.id) != except && way.name.to_lowercase() == wanted);

    if is_taken || wanted == payments::CASH.to_lowercase() {
        invalid!(name => "You already have a way with this name. Give this one another name.");
    }

    Ok(())
}
