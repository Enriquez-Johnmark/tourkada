//! Who wants to hear when a trip without a date gets one.

use std::collections::BTreeMap;

use laravel::model::create;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{atomically, audit, email_accounts, packages, seats};
use crate::mail::DatesSet;
use crate::models::{AuditAction, DateWish, Departure, DepartureStatus, PackageStatus, TourPackage, User};
use crate::philippine_time;

/// An address is not kept longer than this for a trip that never got a date.
const KEPT_DAYS: i64 = 365;

/// Remember an address for a trip that has no date to book.
pub async fn join(package_id: u64, email: &str) -> laravel::Result<()> {
    atomically(async || {
        // The lock keeps the same address from being added twice at the same moment...
        let package = packages::lock(package_id).await?;
        let email = email.to_lowercase();

        if !dates_of(package.id).await?.is_empty() {
            invalid!(email => "There is a date for this trip now. Reload the page to see it.");
        }

        let is_known = DateWish::query()
            .filter(DateWish::tour_package_id.eq(package.id) & DateWish::email.eq(&email))
            .exists()
            .await?;

        if is_known {
            return Ok(());
        }

        create!(DateWish {
            tour_package_id: package.id,
            email: email,
        })
        .await?;

        audit::changed(None, AuditAction::DateWished, &package, None, json!({})).await
    })
    .await
}

/// Forget someone who no longer wants to hear about it.
pub async fn remove(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let wish = DateWish::query()
            .with(DateWish::tour_package)
            .filter(DateWish::id.eq(id))
            .first()
            .await?
            .or_abort(404)?;
        audit::changed(
            Some(actor),
            AuditAction::DateWishRemoved,
            &*wish.tour_package,
            None,
            json!({}),
        )
        .await?;

        wish.delete().await
    })
    .await
}

/// Tell the people of the current company whose trip has a date now, and forget them. Those who waited for too long
/// are forgotten too.
pub async fn tell() -> laravel::Result<()> {
    DateWish::query()
        .filter(DateWish::created_at.lt(laravel::now().timestamp() - (24 * KEPT_DAYS).hours()))
        .delete()
        .await?;

    let mut waiting: BTreeMap<u64, usize> = BTreeMap::new();

    for wish in DateWish::query()
        .filter(DateWish::tour_package.exists_where(TourPackage::status.eq(PackageStatus::Published)))
        .get()
        .await?
    {
        *waiting.entry(wish.tour_package_id).or_default() += 1;
    }

    for package_id in waiting.into_keys() {
        tell_about(package_id).await?;
    }

    Ok(())
}

async fn tell_about(package_id: u64) -> laravel::Result<()> {
    atomically(async || {
        // The lock also keeps two runs from telling the same person twice...
        let package = packages::lock(package_id).await?;
        let dates = dates_of(package.id).await?;

        if dates.is_empty() {
            return Ok(());
        }

        let wishes = DateWish::query()
            .filter(DateWish::tour_package_id.eq(package.id))
            .order_by(DateWish::id.asc())
            .get()
            .await?;
        let count = wishes.len();

        for wish in wishes {
            email_accounts::queue(wish.email.as_str(), DatesSet::of(&package, &dates).await?).await?;
            wish.delete().await?;
        }

        audit::changed(
            None,
            AuditAction::DateWishesTold,
            &package,
            None,
            json!({ "people": count }),
        )
        .await
    })
    .await
}

/// The dates that anyone can book, now or once booking opens, in order.
async fn dates_of(package_id: u64) -> laravel::Result<Vec<Departure>> {
    let now = laravel::now().timestamp();
    let mut departures = Departure::query()
        .with(Departure::tour_package)
        .filter(
            Departure::tour_package_id.eq(package_id)
                & Departure::is_private.eq(false)
                & Departure::is_moving.eq(false)
                & Departure::departs_on.ge(philippine_time::today()?)
                & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .get()
        .await?;
    let ids: Vec<u64> = departures.iter().map(|departure| departure.id).collect();
    let taken = seats::taken(&ids).await?;
    let mut free = Vec::new();

    for departure in departures.drain(..) {
        let taken = taken.get(&departure.id).copied().unwrap_or_default().total();

        if departure.booking_cutoff()? > now && taken < i64::from(departure.capacity) {
            free.push(departure);
        }
    }

    Ok(free)
}
