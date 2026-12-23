use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit;
use crate::actions::bookings::{guest_label, lock};
use crate::models::{AuditAction, Extra, ExtraPer, Guest, TourPackage, User};

/// The extras with these names. One that the guest has already keeps its price, and a new one gets the price of today.
/// The lead guest has the ones for the whole booking, because they are the last to leave it.
pub fn choose(
    package: &TourPackage,
    names: &[String],
    is_lead: bool,
    current: &[Extra],
) -> laravel::Result<Vec<Extra>> {
    let mut chosen: Vec<Extra> = Vec::new();

    for name in names {
        let Some(extra) = current.iter().chain(&*package.extras).find(|extra| extra.name == *name) else {
            invalid!(extras => format!("{name} isn't offered any more. Reload the page."));
        };

        if extra.per == ExtraPer::Booking && !is_lead {
            invalid!(extras => format!("{name} is for the whole booking, so it belongs with the lead guest."));
        }

        if chosen.iter().all(|other| other.name != *name) {
            chosen.push(extra.clone());
        }
    }

    Ok(chosen)
}

pub async fn change(actor: &User, booking_id: u64, guest_id: u64, names: &[String]) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (departure, booking) = lock(booking_id).await?;
        let mut guest = booking
            .guests
            .iter()
            .find(|guest| guest.id == guest_id)
            .cloned()
            .or_abort(404)?;

        if guest.cancelled_at.is_some() {
            invalid!(status => "This guest is cancelled, so their extras can't change.");
        }

        // The agent already has their points for the old total...
        if departure.status.is_final() {
            invalid!(status => format!("This departure is {}, so the price can't change.", departure.status.word()));
        }

        let before = guest.extras.to_vec();
        let after = choose(&departure.tour_package, names, guest.is_lead, &before)?;

        if after == before {
            return Ok(());
        }

        update!(guest { extras: after.clone() }).await?;

        audit::changed(
            Some(actor),
            AuditAction::GuestUpdated,
            &booking,
            Some(json!({ "extras": before })),
            json!({ "guest": guest_label(&guest), "extras": after }),
        )
        .await
    })
    .await
}

/// How many of each extra these guests have, such as "Kayak" and 3.
pub fn count<'a>(guests: impl IntoIterator<Item = &'a Guest>) -> Vec<(&'a str, usize)> {
    let mut counts: Vec<(&str, usize)> = Vec::new();

    for extra in guests.into_iter().flat_map(|guest| guest.extras.iter()) {
        match counts.iter_mut().find(|(name, _)| *name == extra.name) {
            Some((_, count)) => *count += 1,
            None => counts.push((&extra.name, 1)),
        }
    }

    counts
}
