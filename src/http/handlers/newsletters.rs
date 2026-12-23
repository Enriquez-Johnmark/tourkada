use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{audit, news};
use crate::models::{AuditAction, Newsletter, PackageStatus, PortalPolicy, Subscriber, TourPackage, User};
use crate::tenancy;

#[laravel::input(fills = Newsletter)]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewsletterForm {
    #[validate(required, max_length(150))]
    subject: String,
    #[validate(required, max_length(10_000), label = "text")]
    body: String,
    /// One that isn't on the site any more is left out when it is sent.
    #[serde(default)]
    #[validate(max_items(6), each(exists(TourPackage::id)), label = "trips")]
    package_ids: Vec<u64>,
}

pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render(
        "newsletters/Index",
        props! {
            "newsletters" => Newsletter::query().order_by(Newsletter::id.desc()).paginate(20).await?,
            "subscribers" => subscribers().await?,
            "is_on" => tenancy::company().await?.sends_news,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "newsletters/Create",
        props! { "packages" => packages().await? },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<NewsletterForm>,
) -> laravel::Result<Redirect> {
    let newsletter = db::transaction(async |_| {
        let newsletter = create!(Newsletter { ..&form }).await?;
        audit::created(Some(&actor), AuditAction::NewsCreated, &newsletter).await?;

        Ok(newsletter)
    })
    .await?;
    inertia::flash("toast", "Saved as a draft.")?;

    Ok(redirect!(edit, &newsletter))
}

pub async fn edit(Authenticated(user): Authenticated<User>, newsletter: Newsletter) -> laravel::Result<Page> {
    Ok(inertia::render(
        "newsletters/Edit",
        props! {
            "packages" => packages().await?,
            "subscribers" => subscribers().await?,
            "is_on" => tenancy::company().await?.sends_news,
            "my_email" => user.email,
            "newsletter" => newsletter,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    newsletter: Newsletter,
    Valid(form): Valid<NewsletterForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let before = news::lock(newsletter.id).await?;
        let mut changed = before.clone();
        update!(changed { ..&form }).await?;

        audit::updated(&actor, AuditAction::NewsUpdated, &before, &changed).await
    })
    .await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(edit, &newsletter))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, newsletter: Newsletter) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let newsletter = news::lock(newsletter.id).await?;
        newsletter.clone().delete().await?;

        audit::deleted(&actor, AuditAction::NewsDeleted, &newsletter).await
    })
    .await?;
    inertia::flash("toast", "Draft deleted.")?;

    Ok(redirect!(index))
}

async fn subscribers() -> laravel::Result<u64> {
    Subscriber::query()
        .filter(Subscriber::confirmed_at.is_not_null())
        .count()
        .await
}

/// The trips on the site, to choose from.
async fn packages() -> laravel::Result<Vec<Value>> {
    Ok(TourPackage::query()
        .filter(TourPackage::status.eq(PackageStatus::Published))
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?
        .iter()
        .map(|package| json!({ "id": package.id, "title": package.title }))
        .collect())
}
