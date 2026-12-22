use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit;
use crate::models::{AuditAction, Cover, Post, User};
use crate::pictures;

/// Show a post now, or by itself at a later time.
pub async fn publish(actor: &User, id: u64, at: Option<Timestamp>) -> laravel::Result<Post> {
    db::transaction(async |_| {
        let mut post = lock(id).await?;
        let now = laravel::now().timestamp();
        let missing = post.missing_for_publication();

        if post.published_at.is_some_and(|at| at <= now) {
            invalid!(status => "This post is on the site already.");
        }

        if !missing.is_empty() {
            invalid!(status => format!("Before publishing, add {}.", missing.join(" and ")));
        }

        if at.is_some_and(|at| at <= now || at > now + (24 * 366).hours()) {
            invalid!(publish_at => "Choose a time that is still to come, within a year.");
        }

        let at = at.unwrap_or(now);
        update!(post { published_at: at }).await?;
        audit::changed(
            Some(actor),
            AuditAction::PostPublished,
            &post,
            None,
            json!({ "published_at": at }),
        )
        .await?;

        Ok(post)
    })
    .await
}

/// Take a post off the site, or stop one that was going to appear.
pub async fn unpublish(actor: &User, id: u64) -> laravel::Result<Post> {
    db::transaction(async |_| {
        let mut post = lock(id).await?;

        if post.published_at.is_none() {
            invalid!(status => "This post is a draft already.");
        }

        update!(post {
            published_at: None::<Timestamp>
        })
        .await?;
        audit::changed(Some(actor), AuditAction::PostUnpublished, &post, None, json!({})).await?;

        Ok(post)
    })
    .await
}

/// Give a post another picture, or none. The old one is deleted.
pub async fn set_cover(actor: &User, id: u64, cover: Option<Cover>) -> laravel::Result<()> {
    db::transaction(async |_| {
        let before = lock(id).await?;
        let mut post = before.clone();
        update!(post { cover: cover.clone() }).await?;
        pictures::delete(before.cover.iter().flat_map(|cover| cover.files()).collect()).await?;

        audit::updated(actor, AuditAction::PostUpdated, &before, &post).await
    })
    .await
}

pub async fn delete(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let post = lock(id).await?;
        post.clone().delete().await?;
        pictures::delete(post.cover.iter().flat_map(|cover| cover.files()).collect()).await?;

        audit::deleted(actor, AuditAction::PostDeleted, &post).await
    })
    .await
}

/// Lock a post until the surrounding transaction ends, so its history shows the values that were really replaced.
pub async fn lock(id: u64) -> laravel::Result<Post> {
    Post::query()
        .filter(Post::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}
