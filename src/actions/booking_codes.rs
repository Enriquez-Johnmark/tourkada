use laravel::cache;
use laravel::mail;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::mail::BookingCode;
use crate::models::Booking;
use crate::readable_code;

pub const MINUTES: i64 = 10;
const TRIES: u32 = 5;
const CODES_PER_HOUR: u32 = 5;

/// The code that opens a booking now. A booking has one at a time, whichever browser asked for it.
#[derive(Serialize, Deserialize)]
struct Current {
    code: String,
    /// Its tries are counted under this name.
    id: String,
    /// Where it was sent.
    email: String,
}

/// Email a new code to the lead guest. The earlier one stops working. Needs the guests.
pub async fn send(booking: &Booking) -> laravel::Result<()> {
    let Some(email) = lead_email(booking) else {
        invalid!(code => "This booking has no email address. Contact us to see or change it.");
    };

    if rate_limit::attempt(
        &format!("booking-codes:{}", booking.id),
        Limit::per(CODES_PER_HOUR, 1.hour()),
    )
    .await?
    .is_err()
    {
        invalid!(code => "We sent several codes already. Use the newest one, or try again in an hour.");
    }

    let code = readable_code::digits(6);
    let current = Current {
        code: code.clone(),
        id: laravel::str::random(20),
        email: email.to_owned(),
    };
    cache::put(&key(booking), &current, MINUTES.minutes()).await?;

    mail::to(email)
        .queue(BookingCode::new(&booking.reference, code).await?)
        .await
}

/// Check a code and use it up. Answers the address it was sent to. Needs the guests.
pub async fn redeem(booking: &Booking, code: &str) -> laravel::Result<String> {
    const EXPIRED: &str = "This code doesn't work any more. Ask for a new one.";

    // A code that went to an address the booking no longer has proves nothing...
    let Some(current) = cache::get::<Current>(&key(booking))
        .await?
        .filter(|current| lead_email(booking) == Some(&current.email))
    else {
        invalid!(code => EXPIRED);
    };

    if rate_limit::attempt(
        &format!("booking-code-tries:{}", current.id),
        // A shorter time would give tries back while the code still works...
        Limit::per(TRIES, 24.hours()),
    )
    .await?
    .is_err()
    {
        invalid!(code => EXPIRED);
    }

    let typed: String = code.chars().filter(|letter| !letter.is_whitespace()).collect();

    if typed != current.code {
        invalid!(code => "That code isn't right. Check the newest email from us.");
    }

    cache::forget(&key(booking)).await?;

    Ok(current.email)
}

pub fn lead_email(booking: &Booking) -> Option<&str> {
    booking
        .guests
        .iter()
        .find(|guest| guest.is_lead)
        .and_then(|guest| guest.email.as_deref())
}

fn key(booking: &Booking) -> String {
    format!("booking-code:{}", booking.id)
}
