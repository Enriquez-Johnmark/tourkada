use std::borrow::Cow;

use laravel::context;
use laravel::model::create;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::models::{
    AffiliateCode, AuditAction, AuditArea, AuditLog, BlackoutDate, Booking, Company, Conversation, Departure,
    EmailAccount, GiftVoucher, Newsletter, Notice, PaymentAccount, PaymentWay, PlaceText, Post, TourPackage, User,
    Vehicle,
};

pub const IP_ADDRESS: &str = "audit_ip_address";

/// Set on the pages for customers, who have no account to name.
pub const CUSTOMER: &str = "audit_customer";

/// A record whose changes are kept in the audit log.
pub trait Auditable: Serialize {
    const AREA: AuditArea;

    fn audit_id(&self) -> u64;
    fn audit_label(&self) -> Cow<'_, str>;

    /// The fields to keep, as a person reading the history should see them.
    fn audit_fields(&self) -> serde_json::Result<Value> {
        serde_json::to_value(self)
    }
}

impl Auditable for User {
    const AREA: AuditArea = AuditArea::Staff;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.name.as_str().into()
    }
}

impl Auditable for Notice {
    const AREA: AuditArea = AuditArea::Company;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        "every company".into()
    }
}

impl Auditable for TourPackage {
    const AREA: AuditArea = AuditArea::Package;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.title.as_str().into()
    }
}

impl Auditable for PlaceText {
    const AREA: AuditArea = AuditArea::Company;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.name.as_str().into()
    }
}

impl Auditable for Post {
    const AREA: AuditArea = AuditArea::Blog;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.title.as_str().into()
    }

    /// A picture's file name says nothing to a person, unlike what it shows.
    fn audit_fields(&self) -> serde_json::Result<Value> {
        let mut fields = serde_json::to_value(self)?;
        fields["cover"] = json!(self.cover.as_ref().map(|cover| &cover.description));

        Ok(fields)
    }
}

/// Its history is written with `changed` and holds nothing the customer typed, because history can't be deleted.
impl Auditable for Conversation {
    const AREA: AuditArea = AuditArea::Message;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.reference.as_str().into()
    }
}

impl Auditable for Departure {
    const AREA: AuditArea = AuditArea::Departure;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        format!(
            "{}, {} {}",
            self.tour_package.title,
            self.departs_on.strftime("%b %-d, %Y"),
            self.departure_time
        )
        .into()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        let mut fields = serde_json::to_value(self.without_relations())?;
        fields["package"] = self.tour_package.title.clone().into();

        if let Value::Object(fields) = &mut fields {
            fields.remove("tour_package_id");
            fields.remove("departure_schedule_id");
            fields.remove("is_moving");
        }

        Ok(fields)
    }
}

/// Its history is written with `changed`, because it covers the guests too.
impl Auditable for Booking {
    const AREA: AuditArea = AuditArea::Booking;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.reference.as_str().into()
    }
}

/// Its history is written with `changed`, without its code and without the people it is from and for.
impl Auditable for GiftVoucher {
    const AREA: AuditArea = AuditArea::Booking;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.reference.as_str().into()
    }
}

impl Auditable for Newsletter {
    const AREA: AuditArea = AuditArea::Blog;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.subject.as_str().into()
    }
}

impl Auditable for Vehicle {
    const AREA: AuditArea = AuditArea::Departure;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.name.as_str().into()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        let mut fields = serde_json::to_value(self.without_relations())?;
        fields["videos"] = json!(self.videos.iter().map(|video| &video.title).collect::<Vec<_>>());

        Ok(fields)
    }
}

/// Its password is never written down.
impl Auditable for EmailAccount {
    const AREA: AuditArea = AuditArea::Company;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.address.as_str().into()
    }
}

/// Its keys are never written down, only the end of one.
impl Auditable for PaymentAccount {
    const AREA: AuditArea = AuditArea::Company;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.provider.name().into()
    }
}

/// Money goes there, so every change to it is kept.
impl Auditable for PaymentWay {
    const AREA: AuditArea = AuditArea::Company;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.name.as_str().into()
    }

    /// A picture's file name says nothing to a person.
    fn audit_fields(&self) -> serde_json::Result<Value> {
        let mut fields = serde_json::to_value(self)?;
        fields["code"] = self.code.is_some().into();

        Ok(fields)
    }
}

impl Auditable for BlackoutDate {
    const AREA: AuditArea = AuditArea::Departure;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.reason.as_str().into()
    }
}

impl Auditable for AffiliateCode {
    const AREA: AuditArea = AuditArea::Agent;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.code.as_str().into()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        let mut fields = serde_json::to_value(self.without_relations())?;

        if let Value::Object(fields) = &mut fields {
            fields.remove("agent_id");
        }

        Ok(fields)
    }
}

impl Auditable for Company {
    const AREA: AuditArea = AuditArea::Company;

    fn audit_id(&self) -> u64 {
        self.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.name.as_str().into()
    }

    /// A picture's file name says nothing to a person, unlike what it shows.
    fn audit_fields(&self) -> serde_json::Result<Value> {
        let mut fields = serde_json::to_value(self)?;
        fields["about_photo"] = json!(self.about_photo.as_ref().map(|photo| &photo.description));
        fields["bir_certificate"] = json!(self.bir_certificate.as_ref().map(|photo| &photo.description));
        fields["headline_photo"] = json!(self.headline_photo.as_ref().map(|photo| &photo.description));

        Ok(fields)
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

/// Record a change whose fields the caller chooses, such as one to a booking and its guests.
pub async fn changed<S: Auditable>(
    actor: Option<&User>,
    action: AuditAction,
    subject: &S,
    before: Option<Value>,
    after: Value,
) -> laravel::Result<()> {
    let fields = |value: &Value| value.as_object().cloned();

    write(actor, action, subject, before.as_ref().and_then(fields), fields(&after)).await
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
        actor_name: actor.map(actor_name).or_else(customer_name),
        area: S::AREA,
        action: action,
        subject_id: subject.audit_id(),
        subject_label: subject.audit_label().chars().take(255).collect::<String>(),
        before: before.map(Value::Object),
        after: after.map(Value::Object),
        ip_address: context::get_hidden::<String>(IP_ADDRESS),
    })
    .await?;

    Ok(())
}

fn customer_name() -> Option<String> {
    context::get_hidden::<bool>(CUSTOMER)
        .unwrap_or_default()
        .then(|| "The customer".to_owned())
}

/// A company reading its own history should see at once that a change was made by Tourkada.
fn actor_name(actor: &User) -> String {
    if actor.is_platform_admin() {
        format!("{} (Tourkada)", actor.name)
    } else {
        actor.name.clone()
    }
}

fn snapshot<S: Auditable>(subject: &S) -> laravel::Result<Map<String, Value>> {
    let mut fields = match subject.audit_fields()? {
        Value::Object(fields) => fields,
        _ => Map::new(),
    };

    for bookkeeping in ["id", "created_at", "updated_at"] {
        fields.remove(bookkeeping);
    }

    Ok(fields)
}
