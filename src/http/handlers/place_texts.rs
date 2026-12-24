use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::public::places;
use crate::models::{AuditAction, PackageStatus, PlaceText, PortalPolicy, TourPackage, User};
use crate::tenancy;

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct PlaceTextForm {
    #[validate(max_length(2000), label = "text")]
    body: Option<String>,
}

/// A place that the company can write about.
#[derive(Serialize)]
struct Subject {
    name: String,
    slug: String,
    /// Whether a published trip goes there, so that visitors can read the text.
    has_page: bool,
    body: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render(
        "place-texts/Index",
        props! { "reach" => tenancy::company().await?.trip_reach, "places" => subjects().await? },
    ))
}

pub async fn edit(Params(slug): Params<String>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "place-texts/Edit",
        props! { "place" => subject(&slug).await? },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<PlaceTextForm>,
) -> laravel::Result<Redirect> {
    let place = subject(&slug).await?;

    atomically(async || {
        // Two people who write the first text at once wait for each other...
        actions::companies::lock(tenancy::company().await?.id).await?;
        let before = PlaceText::query().filter(PlaceText::slug.eq(&slug)).first().await?;

        match (before, &form.body) {
            (Some(before), Some(body)) => {
                let mut text = before.clone();
                update!(text { body: body }).await?;
                audit::updated(&actor, AuditAction::PlaceTextUpdated, &before, &text).await
            }
            (None, Some(body)) => {
                let text = create!(PlaceText {
                    slug: &slug,
                    name: &place.name,
                    body: body,
                })
                .await?;
                audit::created(Some(&actor), AuditAction::PlaceTextCreated, &text).await
            }
            (Some(before), None) => {
                before.clone().delete().await?;
                audit::deleted(&actor, AuditAction::PlaceTextDeleted, &before).await
            }
            (None, None) => Ok(()),
        }
    })
    .await?;
    inertia::flash(
        "toast",
        match form.body {
            Some(_) => format!("Text about {} saved.", place.name),
            None => format!("{} has no text now.", place.name),
        },
    )?;

    Ok(redirect!(index))
}

/// The places of packages that are published or still being written, and those that only have a text left.
async fn subjects() -> laravel::Result<Vec<Subject>> {
    let mut texts = PlaceText::query().order_by(PlaceText::id.asc()).get().await?;
    let packages = TourPackage::query().filter(TourPackage::status.ne(PackageStatus::Archived));
    let mut subjects: Vec<Subject> = places::of(packages)
        .await?
        .into_iter()
        .map(|place| Subject {
            has_page: place
                .packages
                .iter()
                .any(|package| package.status == PackageStatus::Published),
            body: texts
                .iter()
                .position(|text| text.slug == place.slug)
                .map(|index| texts.remove(index).body),
            name: place.name,
            slug: place.slug,
        })
        .collect();

    subjects.extend(texts.into_iter().map(|text| Subject {
        name: text.name,
        slug: text.slug,
        has_page: false,
        body: Some(text.body),
    }));
    subjects.sort_by(|one, other| one.slug.cmp(&other.slug));

    Ok(subjects)
}

async fn subject(slug: &str) -> laravel::Result<Subject> {
    subjects()
        .await?
        .into_iter()
        .find(|place| place.slug == slug)
        .or_abort(404)
}
