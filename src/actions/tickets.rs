//! What a confirmed guest shows at the meeting point, and what a scan of it says.

use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::url;
use serde::Serialize;

use crate::actions::{pickups, rides};
use crate::http::handlers::public;
use crate::models::{Booking, CheckInPolicy, DepartureStatus, SeatState, User};
use crate::tenancy;

/// Why nobody can check in with a ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Refusal {
    /// No booking of this company has the reference.
    Unknown,
    /// The person who scans doesn't run this trip.
    NotYours,
    Cancelled,
    Unconfirmed,
    Early {
        departs_on: Date,
    },
    Over {
        departs_on: Date,
    },
}

/// Whether there is a ticket to show. Needs the guests, the departure and its package.
pub fn is_valid(booking: &Booking) -> laravel::Result<bool> {
    let departure = &booking.departure;
    let will_run = matches!(
        departure.status,
        DepartureStatus::Scheduled | DepartureStatus::Confirmed
    );

    Ok(will_run && booking.has_confirmed_guest() && departure.last_day() >= departure.today()?)
}

/// The address of a booking's ticket, for whoever gets its emails.
pub async fn link(booking: &Booking) -> laravel::Result<String> {
    url::signed_route(public::tickets::show, (tenancy::company().await?.slug, booking.id))
}

/// The link to its calendar entry.
pub async fn calendar_link(booking: &Booking) -> laravel::Result<String> {
    url::signed_route(
        public::ticket_calendars::show,
        (tenancy::company().await?.slug, booking.id),
    )
}

/// What the code on the ticket holds. The reference alone opens nothing.
pub async fn scan_url(booking: &Booking) -> laravel::Result<String> {
    Ok(format!(
        "{}/tickets/{}",
        tenancy::company_url(&tenancy::company().await?.slug),
        booking.reference
    ))
}

/// Why this person can't check these guests in now, if they can't. Needs the guests, the departure and its package.
pub async fn refusal(user: &User, booking: &Booking) -> laravel::Result<Option<Refusal>> {
    let departure = &booking.departure;
    let departs_on = departure.departs_on;

    // Whoever doesn't run the trip learns nothing else about it...
    if !user.can(CheckInPolicy::open, &**departure).await? {
        return Ok(Some(Refusal::NotYours));
    }

    let is_called_off = matches!(departure.status, DepartureStatus::Cancelled | DepartureStatus::Moved);

    Ok(match booking.state() {
        SeatState::Cancelled => Some(Refusal::Cancelled),
        _ if is_called_off => Some(Refusal::Cancelled),
        SeatState::Held | SeatState::Expired => Some(Refusal::Unconfirmed),
        SeatState::Confirmed if departure.last_day() < departure.today()? => Some(Refusal::Over { departs_on }),
        SeatState::Confirmed if !departure.takes_check_ins()? => Some(match departure.status {
            DepartureStatus::Completed => Refusal::Over { departs_on },
            _ => Refusal::Early { departs_on },
        }),
        SeatState::Confirmed => None,
    })
}

/// The trip as an entry that calendar apps read. Needs the departure and its package.
pub async fn calendar(booking: &Booking) -> laravel::Result<String> {
    let departure = &booking.departure;
    let package = &departure.tour_package;
    let leaves = departure.leaves_at()?;
    let pickup = pickups::of(booking, departure)?;
    // Their day starts where the van picks them up...
    let starts = match pickup.as_ref().map(|pickup| (pickup.day, &pickup.time)) {
        Some((Some(day), Some(time))) => departure.moment(day, time)?,
        _ => leaves,
    };
    let place = pickup
        .map(|pickup| pickup.place)
        .or_else(|| package.meeting_point.clone());
    let ends = match &package.arrival_time {
        _ if departure.is_ride() => leaves + i64::from(rides::of_package(package.id).await?.minutes).minutes(),
        Some(time) => departure.moment(departure.last_day(), time)?,
        None => departure.moment(departure.last_day() + 1.day(), "00:00")?,
    };
    let stamp = |moment: laravel::time::Timestamp| moment.strftime("%Y%m%dT%H%M%SZ").to_string();
    let company = tenancy::company().await?;
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//Tourkada//Ticket//EN".to_owned(),
        "METHOD:PUBLISH".to_owned(),
        "BEGIN:VEVENT".to_owned(),
        format!("UID:{}@{}", booking.reference, company.slug),
        format!("DTSTAMP:{}", stamp(laravel::now().timestamp())),
        format!("DTSTART:{}", stamp(starts)),
        format!("DTEND:{}", stamp(ends.max(leaves))),
        format!("SUMMARY:{}", escaped(&format!("{}, {}", package.title, company.name))),
        format!(
            "DESCRIPTION:{}",
            escaped(&format!(
                "Booking {}\nYour ticket: {}",
                booking.reference,
                link(booking).await?
            ))
        ),
    ];
    lines.extend(place.map(|place| format!("LOCATION:{}", escaped(&place))));
    lines.extend(["END:VEVENT".to_owned(), "END:VCALENDAR".to_owned()]);

    Ok(lines.iter().map(|line| folded(line)).collect())
}

/// These four mean something else in a calendar file.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

/// A line of a calendar file holds at most 75 bytes, and goes on after a line break and a space.
fn folded(line: &str) -> String {
    let mut text = String::new();
    let mut length = 0;

    for letter in line.chars() {
        if length + letter.len_utf8() > 74 {
            text.push_str("\r\n ");
            length = 1;
        }

        text.push(letter);
        length += letter.len_utf8();
    }

    text + "\r\n"
}
