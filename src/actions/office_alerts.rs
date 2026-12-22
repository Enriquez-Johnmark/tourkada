use laravel::mail;

use crate::mail::{StaffAlert, long_day};
use crate::models::{Booking, Departure};
use crate::tenancy;

/// Tell the company at its contact address what a customer did. It names no guests, because email can be forwarded.
/// Needs the booking's guests and the departure's package.
pub async fn send(booking: &Booking, departure: &Departure, subject: &str, text: &str) -> laravel::Result<()> {
    let Some(office) = tenancy::company().await?.contact_email else {
        return Ok(());
    };
    let coming = booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .count();
    let item = format!(
        "{}: {}, {}, {coming} guest{}",
        booking.reference,
        departure.tour_package.title,
        long_day(departure.departs_on),
        if coming == 1 { "" } else { "s" }
    );
    let alert = StaffAlert::about(subject, text, &[(item, format!("/bookings/{}", booking.id))]).await?;

    mail::to(office.as_str()).queue(alert).await
}
