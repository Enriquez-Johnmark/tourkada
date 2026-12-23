//! Who wants to hear when a full departure has seats again. Waiting never holds a seat (BR-14h).

use std::collections::BTreeSet;

use laravel::db;
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{audit, departures, seats};
use crate::mail::SeatsFree;
use crate::models::{AuditAction, Departure, User, WaitingListEntry};
use crate::philippine_time;

/// How long someone who was told has before their seats are offered to the next person too.
const TURN_HOURS: i64 = 24;

/// Put an address on the list of a full departure, or at the end of it when it was told before.
pub async fn join(departure_id: u64, email: &str, guests: i32) -> laravel::Result<()> {
    db::transaction(async |_| {
        let departure = departures::lock(departure_id).await?;

        if !is_on_sale(&departure)? {
            invalid!(email => "This date doesn't take bookings any more. Choose another one.");
        }

        if guests > departure.capacity {
            invalid!(guests => format!("This trip takes {} guests at most.", departure.capacity));
        }

        if i64::from(guests) <= seats_left(&departure).await? {
            invalid!(guests => "There are enough seats for you now, so you can book.");
        }

        let email = email.to_lowercase();
        let found = WaitingListEntry::query()
            .filter(WaitingListEntry::departure_id.eq(departure.id) & WaitingListEntry::email.eq(&email))
            .first()
            .await?;

        match found {
            Some(mut entry) if entry.told_at.is_some() => {
                update!(entry {
                    guests: guests,
                    asked_at: laravel::now(),
                    told_at: None
                })
                .await?;
            }
            // Asking twice doesn't cost anyone their place...
            Some(mut entry) => update!(entry { guests: guests }).await?,
            None => {
                create!(WaitingListEntry {
                    departure_id: departure.id,
                    email: email,
                    guests: guests,
                    asked_at: laravel::now(),
                })
                .await?;
            }
        }

        audit::changed(
            None,
            AuditAction::WaitingListJoined,
            &departure,
            None,
            json!({ "guests": guests }),
        )
        .await
    })
    .await
}

/// Take someone off the list.
pub async fn remove(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let entry = WaitingListEntry::query()
            .with(WaitingListEntry::departure.with(Departure::tour_package))
            .filter(WaitingListEntry::id.eq(id))
            .first()
            .await?
            .or_abort(404)?;
        audit::changed(
            Some(actor),
            AuditAction::WaitingListLeft,
            &*entry.departure,
            None,
            json!({ "guests": entry.guests }),
        )
        .await?;

        entry.delete().await
    })
    .await
}

/// Someone who booked doesn't wait any more, so the seats they took are not kept for them twice.
pub async fn booked(departure_id: u64, email: &str) -> laravel::Result<()> {
    WaitingListEntry::query()
        .filter(
            WaitingListEntry::departure_id.eq(departure_id) & WaitingListEntry::email.eq(email.to_lowercase().as_str()),
        )
        .delete()
        .await?;

    Ok(())
}

/// Tell the people of the current company who wait for seats that are free now, in the order they asked, and forget
/// those whose trip has left.
pub async fn offer() -> laravel::Result<()> {
    let today = philippine_time::today()?;
    WaitingListEntry::query()
        .filter(WaitingListEntry::departure.exists_where(Departure::departs_on.lt(today)))
        .delete()
        .await?;

    let waiting: BTreeSet<u64> = WaitingListEntry::query()
        .filter(WaitingListEntry::told_at.is_null())
        .get()
        .await?
        .iter()
        .map(|entry| entry.departure_id)
        .collect();

    for departure_id in waiting {
        offer_seats_of(departure_id).await?;
    }

    Ok(())
}

async fn offer_seats_of(departure_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        // The lock also keeps two runs from telling the same person twice...
        let departure = departures::lock(departure_id).await?;

        if !is_on_sale(&departure)? {
            return Ok(());
        }

        let entries = WaitingListEntry::query()
            .filter(WaitingListEntry::departure_id.eq(departure.id))
            .order_by(WaitingListEntry::asked_at.asc())
            .order_by(WaitingListEntry::id.asc())
            .get()
            .await?;
        let turn_started = laravel::now().timestamp() - TURN_HOURS.hours();
        // Whoever was told lately may still be booking, so nobody else hears about the same seats yet...
        let in_turn: i64 = entries
            .iter()
            .filter(|entry| entry.told_at.is_some_and(|told| told > turn_started))
            .map(|entry| i64::from(entry.guests))
            .sum();
        let mut left = seats_left(&departure).await? - in_turn;

        for mut entry in entries {
            let guests = i64::from(entry.guests);

            // A larger group keeps its place, and a smaller one behind it can use what is free...
            if entry.told_at.is_some() || guests > left {
                continue;
            }

            left -= guests;
            update!(entry {
                told_at: laravel::now()
            })
            .await?;
            mail::to(entry.email.as_str())
                .queue(SeatsFree::on(&departure, entry.guests).await?)
                .await?;
            audit::changed(
                None,
                AuditAction::WaitingListTold,
                &departure,
                None,
                json!({ "guests": entry.guests }),
            )
            .await?;
        }

        Ok(())
    })
    .await
}

async fn seats_left(departure: &Departure) -> laravel::Result<i64> {
    Ok(i64::from(departure.capacity) - seats::taken_on(departure).await?.total())
}

/// Needs the package.
fn is_on_sale(departure: &Departure) -> laravel::Result<bool> {
    Ok(departure.takes_bookings()? && departure.booking_cutoff()? > laravel::now().timestamp())
}
