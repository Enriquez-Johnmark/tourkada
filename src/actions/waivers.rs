//! What guests sign before a trip that needs it.

use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::url;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::{audit, bookings, tickets};
use crate::http::handlers::public;
use crate::models::{AuditAction, Booking, Departure, Guest, SeatState, TourPackage, Waiver};
use crate::tenancy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WaiverState {
    Signed,
    Missing,
}

/// The waivers that the guests of some bookings signed, and whether everyone else still has to.
#[derive(Default)]
pub struct Signed {
    is_needed: bool,
    by_guest: HashMap<u64, Waiver>,
}

impl Signed {
    /// Nothing for a guest who never has to sign.
    pub fn state_of(&self, guest: &Guest) -> Option<WaiverState> {
        if self.by_guest.contains_key(&guest.id) {
            return Some(WaiverState::Signed);
        }

        self.is_needed.then_some(WaiverState::Missing)
    }

    pub fn by(&self, guest: &Guest) -> Option<&Waiver> {
        self.by_guest.get(&guest.id)
    }

    /// Whether a guest who comes along still has to sign. Needs the booking's guests.
    pub fn is_missing_on(&self, booking: &Booking) -> bool {
        confirmed(booking).any(|guest| self.state_of(guest) == Some(WaiverState::Missing))
    }
}

/// The words that guests of a package sign, if they have to sign any.
pub async fn words(package: &TourPackage) -> laravel::Result<Option<String>> {
    Ok(tenancy::company().await?.waiver.filter(|_| package.needs_waiver))
}

/// What the guests of these bookings signed. They must all be for trips of this package.
pub async fn of<'a>(package: &TourPackage, bookings: impl IntoIterator<Item = &'a Booking>) -> laravel::Result<Signed> {
    let ids: Vec<u64> = bookings.into_iter().map(|booking| booking.id).collect();

    Ok(Signed {
        is_needed: words(package).await?.is_some(),
        by_guest: Waiver::query()
            .filter(Waiver::booking_id.is_in(ids))
            .get()
            .await?
            .into_iter()
            .map(|waiver| (waiver.guest_id, waiver))
            .collect(),
    })
}

/// Where the guests of a booking sign, while one of them still has to. Needs the guests, the departure and its package.
pub async fn link(booking: &Booking) -> laravel::Result<Option<String>> {
    if !tickets::is_valid(booking)?
        || !of(&booking.departure.tour_package, [booking])
            .await?
            .is_missing_on(booking)
    {
        return Ok(None);
    }

    Ok(Some(sign_url(booking).await?))
}

/// The address of the page where they sign, for whoever gets the booking's emails or runs its trip.
pub async fn sign_url(booking: &Booking) -> laravel::Result<String> {
    url::signed_route(public::my_waivers::show, (tenancy::company().await?.slug, booking.id))
}

pub fn confirmed(booking: &Booking) -> impl Iterator<Item = &Guest> {
    let now = laravel::now().timestamp();

    booking
        .guests
        .iter()
        .filter(move |guest| guest.state_at(now) == SeatState::Confirmed)
}

/// Sign for one or more guests. Whoever has the booking's link can, as with a paper that goes around the table.
/// `read` is what the page showed, so nobody signs words that changed in the meantime.
pub async fn sign(booking_id: u64, guest_ids: &[u64], name: &str, read: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (_, mut booking) = bookings::lock(booking_id).await?;
        booking.load(Booking::departure.with(Departure::tour_package)).await?;
        let words = words(&booking.departure.tour_package).await?.or_abort(404)?;

        if !tickets::is_valid(&booking)? {
            invalid!(status => "This trip is over, or the booking isn't confirmed any more.");
        }

        if same_words(&words) != same_words(read) {
            invalid!(status => "We changed these words while you were reading. Reload the page and read them again.");
        }

        let signed = of(&booking.departure.tour_package, [&booking]).await?;
        let guests: Vec<&Guest> = confirmed(&booking)
            .filter(|guest| guest_ids.contains(&guest.id) && signed.by(guest).is_none())
            .collect();

        if guests.is_empty() {
            invalid!(guests => "Choose who you sign for.");
        }

        if guests.iter().any(|guest| guest.name().is_none()) {
            invalid!(guests => "Add the names of these guests to your booking first.");
        }

        for guest in &guests {
            create!(Waiver {
                booking_id: booking.id,
                guest_id: guest.id,
                signed_by: name,
                body: &words,
                signed_at: laravel::now(),
            })
            .await?;
        }

        audit::changed(
            None,
            AuditAction::WaiverSigned,
            &booking,
            None,
            json!({ "guests": guests.len() }),
        )
        .await
    })
    .await
}

/// A browser sends line breaks in its own way.
fn same_words(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}
