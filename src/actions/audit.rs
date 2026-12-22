use laravel::context;
use laravel::model::create;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::models::{AuditAction, AuditArea, AuditLog, Company, TourPackage, User};

pub const IP_ADDRESS: &str = "audit_ip_address";

/// A record whose changes are kept in the audit log.
pub trait Auditable: Serialize {
    const AREA: AuditArea;

    fn audit_id(&self) -> u64;
    fn audit_label(&self) -> &str;
}

impl Auditable for User {
    const AREA: AuditArea = AuditArea::Staff;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> &str {
        &self.name
    }
}

impl Auditable for TourPackage {
    const AREA: AuditArea = AuditArea::Package;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> &str {
        &self.title
    }
}

impl Auditable for Company {
    const AREA: AuditArea = AuditArea::Company;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> &str {
        &self.name
    }
}

/// Record something that happened without changing any field.
pub async fn event<S: Auditable>(actor: &User, action: AuditAction, subject: &S) -> laravel::Result<()> {
    write(Some(actor), action, subject, None, None).await
}

/// Call inside the transaction that creates the record, so neither is saved without the other.
pub async fn created<S: Auditable>(actor: Option<&User>, action: AuditAction, subject: &S) -> laravel::Result<()> {
    write(actor, action, subject, None, Some(snapshot(subject)?)).await
}

/// Record only the fields that differ, and nothing at all when none do.
pub async fn updated<S: Auditable>(actor: &User, action: AuditAction, before: &S, after: &S) -> laravel::Result<()> {
    let mut old = snapshot(before)?;
    let mut new = snapshot(after)?;

    old.retain(|field, value| new.get(field) != Some(value));
    new.retain(|field, _| old.contains_key(field));

    if new.is_empty() {
        return Ok(());
    }

    write(Some(actor), action, after, Some(old), Some(new)).await
}

pub async fn deleted<S: Auditable>(actor: &User, action: AuditAction, subject: &S) -> laravel::Result<()> {
    write(Some(actor), action, subject, Some(snapshot(subject)?), None).await
}

/// Record a sign-in event, where the person may be unknown.
pub async fn access(action: AuditAction, user: Option<&User>, login: &str) -> laravel::Result<()> {
    create!(AuditLog {
        actor_id: user.map(|user| user.id),
        actor_name: user.map(|user| user.name.clone()),
        area: AuditArea::Access,
        action: action,
        subject_id: user.map(|user| user.id),
        subject_label: login.chars().take(255).collect::<String>(),
        ip_address: context::get_hidden::<String>(IP_ADDRESS),
    })
    .await?;

    Ok(())
}

async fn write<S: Auditable>(
    actor: Option<&User>,
    action: AuditAction,
    subject: &S,
    before: Option<Map<String, Value>>,
    after: Option<Map<String, Value>>,
) -> laravel::Result<()> {
    create!(AuditLog {
        actor_id: actor.map(|actor| actor.id),
        actor_name: actor.map(actor_name),
        area: S::AREA,
        action: action,
        subject_id: subject.audit_id(),
        subject_label: subject.audit_label(),
        before: before.map(Value::Object),
        after: after.map(Value::Object),
        ip_address: context::get_hidden::<String>(IP_ADDRESS),
    })
    .await?;

    Ok(())
}

/// A company reading its own history should see at once that a change was made by Tourkada.
fn actor_name(actor: &User) -> String {
    if actor.is_platform_admin() {
        format!("{} (Tourkada)", actor.name)
    } else {
        actor.name.clone()
    }
}

fn snapshot<S: Serialize>(subject: &S) -> laravel::Result<Map<String, Value>> {
    let mut fields = match serde_json::to_value(subject)? {
        Value::Object(fields) => fields,
        _ => Map::new(),
    };

    for bookkeeping in ["id", "created_at", "updated_at"] {
        fields.remove(bookkeeping);
    }

    Ok(fields)
}
