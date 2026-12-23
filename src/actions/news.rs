//! News by email. Only someone who said yes from their own inbox gets it, and one press stops it.

use laravel::db;
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit;
use crate::jobs::SendNews;
use crate::mail::{ConfirmNews, News};
use crate::models::{AuditAction, Newsletter, PackageStatus, Subscriber, TourPackage, User};
use crate::tenancy;

/// How long someone has to say yes. After that we forget that anyone typed their address.
const DAYS_TO_CONFIRM: i64 = 7;

/// Someone typed this address, who may not be its owner. So all it gets is one question.
pub async fn ask(email: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let email = email.to_lowercase();
        let found = Subscriber::query()
            .filter(Subscriber::email.eq(&email))
            .lock_for_update()
            .first()
            .await?;

        let subscriber = match found {
            // The page says the same as for a new address, so nobody can find out who gets the news...
            Some(subscriber) if subscriber.confirmed_at.is_some() => return Ok(()),
            Some(mut subscriber) => {
                update!(subscriber {
                    asked_at: laravel::now()
                })
                .await?;

                subscriber
            }
            None => {
                create!(Subscriber {
                    email: email,
                    asked_at: laravel::now(),
                })
                .await?
            }
        };

        mail::to(subscriber.email.as_str())
            .queue(ConfirmNews::to(&subscriber).await?)
            .await
    })
    .await
}

/// They said yes on the page that only their inbox leads to.
pub async fn confirm(id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let Some(mut subscriber) = lock_subscriber(id).await? else {
            invalid!(status => "This link is too old. Ask for the news again on our site.");
        };

        if subscriber.confirmed_at.is_some() {
            return Ok(());
        }

        update!(subscriber {
            confirmed_at: laravel::now()
        })
        .await?;

        audit::changed(
            None,
            AuditAction::NewsJoined,
            &tenancy::company().await?,
            None,
            json!({}),
        )
        .await
    })
    .await
}

/// Stop at once, and forget the address. Asking twice is fine.
pub async fn stop(actor: Option<&User>, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let Some(subscriber) = lock_subscriber(id).await? else {
            return Ok(());
        };
        let had_joined = subscriber.confirmed_at.is_some();
        subscriber.delete().await?;

        if had_joined {
            audit::changed(
                actor,
                AuditAction::NewsLeft,
                &tenancy::company().await?,
                None,
                json!({}),
            )
            .await?;
        }

        Ok(())
    })
    .await
}

/// Forget the addresses that never said yes.
pub async fn forget_unanswered() -> laravel::Result<()> {
    Subscriber::query()
        .filter(
            Subscriber::confirmed_at.is_null()
                & Subscriber::asked_at.lt(laravel::now().timestamp() - (24 * DAYS_TO_CONFIRM).hours()),
        )
        .delete()
        .await?;

    Ok(())
}

/// Send it to everyone who said yes. It goes out once.
pub async fn send(actor: &User, id: u64) -> laravel::Result<i32> {
    db::transaction(async |_| {
        let company = tenancy::company().await?;
        let mut newsletter = lock(id).await?;
        let subscribers = Subscriber::query()
            .filter(Subscriber::confirmed_at.is_not_null())
            .order_by(Subscriber::id.asc())
            .get()
            .await?;

        if !company.sends_news {
            invalid!(status => "Turn on news by email in the settings first.");
        }

        if subscribers.is_empty() {
            invalid!(status => "Nobody gets your news yet.");
        }

        let recipients = i32::try_from(subscribers.len())?;
        update!(newsletter {
            sent_at: laravel::now(),
            sent_by: actor.name.as_str(),
            recipients: recipients,
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::NewsSent,
            &newsletter,
            None,
            json!({ "recipients": recipients }),
        )
        .await?;

        for subscriber in subscribers {
            SendNews {
                company_id: company.id,
                newsletter_id: newsletter.id,
                subscriber_id: subscriber.id,
            }
            .dispatch()
            .await?;
        }

        Ok(recipients)
    })
    .await
}

/// The email for one person, unless they stopped the news meanwhile.
pub async fn prepare(newsletter_id: u64, subscriber_id: u64) -> laravel::Result<Option<(String, News)>> {
    let Some(subscriber) = Subscriber::query()
        .filter(Subscriber::id.eq(subscriber_id) & Subscriber::confirmed_at.is_not_null())
        .first()
        .await?
    else {
        return Ok(None);
    };
    let Some(newsletter) = Newsletter::find(newsletter_id).await? else {
        return Ok(None);
    };
    let news = News::of(&newsletter, &packages(&newsletter).await?, Some(&subscriber)).await?;

    Ok(Some((subscriber.email, news)))
}

/// The packages it shows that are still on the site, in the order that was chosen.
pub async fn packages(newsletter: &Newsletter) -> laravel::Result<Vec<TourPackage>> {
    let ids = &*newsletter.package_ids;
    let mut packages = TourPackage::query()
        .filter(TourPackage::id.is_in(ids.clone()) & TourPackage::status.eq(PackageStatus::Published))
        .get()
        .await?;
    packages.sort_by_key(|package| ids.iter().position(|id| *id == package.id));

    Ok(packages)
}

/// Lock one that didn't go out yet, because what people received can't change.
pub async fn lock(id: u64) -> laravel::Result<Newsletter> {
    let newsletter = Newsletter::query()
        .filter(Newsletter::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)?;

    if newsletter.sent_at.is_some() {
        invalid!(status => "This went out already, so it can't change any more.");
    }

    Ok(newsletter)
}

async fn lock_subscriber(id: u64) -> laravel::Result<Option<Subscriber>> {
    Subscriber::query()
        .filter(Subscriber::id.eq(id))
        .lock_for_update()
        .first()
        .await
}
