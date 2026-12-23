use laravel::validation::invalid;

use crate::actions::{email_accounts, one_time_codes};
use crate::mail::OneTimeCode;
use crate::models::Booking;

/// Email a new code to the lead guest. Needs the guests.
pub async fn send(booking: &Booking) -> laravel::Result<()> {
    let Some(email) = lead_email(booking) else {
        invalid!(code => "This booking has no email address. Contact us to see or change it.");
    };
    let code = one_time_codes::issue(&subject(booking), email).await?;

    email_accounts::queue(
        email,
        OneTimeCode::new(&format!("your booking {}", booking.reference), code).await?,
    )
    .await
}

/// Check a code and use it up. Answers the address it was sent to. Needs the guests.
pub async fn redeem(booking: &Booking, code: &str) -> laravel::Result<String> {
    let email = lead_email(booking);
    one_time_codes::redeem(&subject(booking), email, code).await?;

    Ok(email.unwrap_or_default().to_owned())
}

pub fn lead_email(booking: &Booking) -> Option<&str> {
    booking
        .guests
        .iter()
        .find(|guest| guest.is_lead)
        .and_then(|guest| guest.email.as_deref())
}

fn subject(booking: &Booking) -> String {
    format!("booking:{}", booking.id)
}
