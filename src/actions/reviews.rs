use std::collections::HashMap;

use laravel::db;
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::{atomically, audit, bookings};
use crate::mail::StaffAlert;
use crate::models::{
    AuditAction, Booking, Departure, DepartureStatus, GuestEmail, GuestEmailKind, HiddenBecause, Review, TourPackage,
    User,
};
use crate::{philippine_time, tenancy};

/// Guests are asked in this many days after their trip, so turning it on doesn't write to everyone from last year.
const ASK_WITHIN_DAYS: i64 = 14;
/// As many days as an itinerary can have, to find the trips that ended lately by the day they left.
pub const LONGEST_TRIP_DAYS: i64 = 30;

/// What guests think of a trip, or of the whole company.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Score {
    /// Rounded to one decimal.
    pub average: f64,
    pub count: i64,
}

/// What a guest sends.
pub struct Written {
    pub rating: i32,
    pub author: String,
    pub body: Option<String>,
}

/// Whether the trip is over and someone on the booking was on it. Needs the guests, the departure and its package.
pub fn has_travelled(booking: &Booking) -> laravel::Result<bool> {
    let departure = &booking.departure;
    let has_run = matches!(
        departure.status,
        DepartureStatus::Confirmed | DepartureStatus::Completed
    ) || booking.guests.iter().any(|guest| guest.arrived_at.is_some());
    let was_called_off = matches!(departure.status, DepartureStatus::Cancelled | DepartureStatus::Moved);

    Ok(has_run
        && !was_called_off
        && departure.last_day() < philippine_time::today()?
        && booking
            .guests
            .iter()
            .any(|guest| guest.confirmed_at.is_some() && guest.cancelled_at.is_none() && guest.no_show_at.is_none()))
}

/// Ask the guests of the current company who came back lately. Each booking is asked once.
pub async fn ask() -> laravel::Result<()> {
    if !tenancy::company().await?.asks_for_reviews {
        return Ok(());
    }

    let today = philippine_time::today()?;
    let asked = GuestEmail::query()
        .filter(GuestEmail::kind.eq(GuestEmailKind::ReviewRequest))
        .select_column(GuestEmail::booking_id);
    let written = Review::query().select_column(Review::booking_id);
    let found = Booking::query()
        .with((
            Booking::guests,
            Booking::agent,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(
            Booking::departure.exists_where(
                Departure::departs_on.between(today - (ASK_WITHIN_DAYS + LONGEST_TRIP_DAYS).days(), today - 1.day()),
            ) & Booking::guest_details_deleted_at.is_null()
                // A ride is no trip to tell others about (D-144)...
                & !Booking::departure.exists_where(Departure::busy_from.is_not_null())
                & Booking::id.is_not_in(asked)
                & Booking::id.is_not_in(written),
        )
        .order_by(Booking::id.asc())
        .get()
        .await?;

    for booking in &found {
        // An agent wasn't on the trip, so only the guest's own address counts...
        let has_address = booking
            .guests
            .iter()
            .any(|guest| guest.is_lead && guest.email.is_some());
        let is_recent = booking.departure.last_day() >= today - ASK_WITHIN_DAYS.days();

        if !has_address || !is_recent || !has_travelled(booking)? {
            continue;
        }

        let email = NewEmail {
            kind: GuestEmailKind::ReviewRequest,
            subject: format!("How was {}?", booking.departure.tour_package.title),
            message: "Thank you for travelling with us. Would you tell other travellers how it was?\n\n\
                It takes a minute. Your review and the name you choose appear on our site."
                .to_owned(),
            once_key: Some(format!("review:{}", booking.id)),
        };
        guest_emails::queue(None, booking, email).await?;
    }

    Ok(())
}

/// The review of a booking, if it has one.
pub async fn of_booking(booking_id: u64) -> laravel::Result<Option<Review>> {
    Review::query().filter(Review::booking_id.eq(booking_id)).first().await
}

/// Save what a guest wrote, or change what they wrote before. The history never repeats the words, because it can't be
/// deleted.
pub async fn save(booking_id: u64, written: Written) -> laravel::Result<()> {
    atomically(async || {
        let mut booking = locked(booking_id).await?;

        if let Some(mut review) = of_booking(booking_id).await? {
            let before = review.rating;
            update!(review {
                rating: written.rating,
                author: written.author,
                body: written.body,
            })
            .await?;

            return audit::changed(
                None,
                AuditAction::ReviewChanged,
                &booking,
                Some(json!({ "rating": before })),
                json!({ "rating": written.rating }),
            )
            .await;
        }

        create!(Review {
            booking_id: booking_id,
            tour_package_id: booking.departure.tour_package_id,
            rating: written.rating,
            author: written.author,
            body: written.body,
            travelled_on: booking.departure.departs_on,
        })
        .await?;
        audit::changed(
            None,
            AuditAction::ReviewWritten,
            &booking,
            None,
            json!({ "rating": written.rating }),
        )
        .await?;
        booking.load(Booking::departure.with(Departure::tour_package)).await?;

        tell_office(&booking, written.rating).await
    })
    .await
}

/// Delete a review because the guest wants it gone. Answers whether there was one.
pub async fn withdraw(actor: Option<&User>, booking_id: u64) -> laravel::Result<bool> {
    atomically(async || {
        let (_, booking) = bookings::lock(booking_id).await?;
        let Some(review) = of_booking(booking_id).await? else {
            return Ok(false);
        };
        review.delete().await?;
        audit::changed(actor, AuditAction::ReviewDeleted, &booking, None, json!({})).await?;

        Ok(true)
    })
    .await
}

/// Write the company's public reply, or remove it.
pub async fn reply(actor: &User, id: u64, text: Option<String>) -> laravel::Result<()> {
    atomically(async || {
        let mut review = lock(id).await?;
        let replied_at: Option<Timestamp> = text.is_some().then(|| laravel::now().timestamp());
        let action = if text.is_some() {
            AuditAction::ReviewAnswered
        } else {
            AuditAction::ReviewAnswerRemoved
        };
        update!(review {
            reply: text,
            replied_at: replied_at,
        })
        .await?;

        audit::changed(Some(actor), action, &*review.booking, None, json!({})).await
    })
    .await
}

pub async fn hide(actor: &User, id: u64, because: HiddenBecause) -> laravel::Result<()> {
    atomically(async || {
        let mut review = lock(id).await?;

        if review.hidden_because.is_some() {
            invalid!(status => "This review is off the site already.");
        }

        update!(review {
            hidden_because: because
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::ReviewHidden,
            &*review.booking,
            None,
            json!({ "hidden_because": because }),
        )
        .await
    })
    .await
}

pub async fn show(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let mut review = lock(id).await?;

        if review.hidden_because.is_none() {
            invalid!(status => "This review is on the site already.");
        }

        update!(review {
            hidden_because: None::<HiddenBecause>
        })
        .await?;

        audit::changed(Some(actor), AuditAction::ReviewShown, &*review.booking, None, json!({})).await
    })
    .await
}

/// How many reviews on the site gave each rating, from 5 down to 1.
pub type Ratings = [i64; 5];

/// The ratings of each package that has reviews on the site.
pub async fn ratings() -> laravel::Result<HashMap<u64, Ratings>> {
    let rows = db::query!(
        "SELECT tour_package_id, rating, count(*) AS count
         FROM reviews WHERE hidden_because IS NULL GROUP BY tour_package_id, rating"
    )
    .select()
    .await?;
    let mut ratings: HashMap<u64, Ratings> = HashMap::new();

    for row in &rows {
        let package_id = row.try_get::<i64>("tour_package_id")?.try_into()?;
        let index = usize::try_from(5 - row.try_get::<i32>("rating")?)?;
        ratings.entry(package_id).or_default()[index] = row.try_get("count")?;
    }

    Ok(ratings)
}

/// The ratings of every package together.
pub fn sum<'a>(ratings: impl IntoIterator<Item = &'a Ratings>) -> Ratings {
    let mut total = Ratings::default();

    for ratings in ratings {
        for (total, count) in total.iter_mut().zip(ratings) {
            *total += count;
        }
    }

    total
}

/// `None` when nobody has written yet.
pub fn score(ratings: &Ratings) -> laravel::Result<Option<Score>> {
    let count: i64 = ratings.iter().sum();
    let stars: i64 = ratings
        .iter()
        .zip([5, 4, 3, 2, 1])
        .map(|(count, stars)| count * stars)
        .sum();

    if count == 0 {
        return Ok(None);
    }

    // In tenths, rounded to the nearest...
    let tenths = i32::try_from((stars * 20 + count) / (count * 2))?;

    Ok(Some(Score {
        average: f64::from(tenths) / 10.0,
        count,
    }))
}

/// A booking that may be reviewed, locked so that two answers at once can't both be the first.
async fn locked(booking_id: u64) -> laravel::Result<Booking> {
    let (_, mut booking) = bookings::lock(booking_id).await?;
    booking.load(Booking::departure.with(Departure::tour_package)).await?;
    laravel::abort_unless(may_write(&booking)?, 404)?;

    Ok(booking)
}

/// Someone who asked us to forget them isn't asked again. Needs what `has_travelled` needs.
pub fn may_write(booking: &Booking) -> laravel::Result<bool> {
    Ok(booking.guest_details_deleted_at.is_none() && has_travelled(booking)?)
}

async fn lock(id: u64) -> laravel::Result<Review> {
    Review::query()
        .with(Review::booking)
        .filter(Review::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn tell_office(booking: &Booking, rating: i32) -> laravel::Result<()> {
    let Some(office) = tenancy::company().await?.contact_email else {
        return Ok(());
    };
    let package: &TourPackage = &booking.departure.tour_package;
    let item = format!("{}: {}, {rating} of 5", booking.reference, package.title);
    let alert = StaffAlert::about(
        &format!("New review: {rating} of 5 for {}", package.title),
        "A guest wrote about their trip. It is on your site now. You can reply to it there, for everyone to read.",
        &[(item, "/guest-reviews".to_owned())],
    )
    .await?;

    mail::to(office.as_str()).queue(alert).await
}
