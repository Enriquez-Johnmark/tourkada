use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::audit;
use crate::models::{AuditAction, Booking, Departure, Guest, SeatState, User};

#[laravel::query]
pub struct GuestListFilters {
    /// Show guests whose seats are only held, too.
    #[default]
    held: bool,
}

pub async fn show(mut departure: Departure, Query(filters): Query<GuestListFilters>) -> laravel::Result<Page> {
    departure.load((Departure::tour_package, Departure::staff)).await?;

    let now = laravel::now().timestamp();
    let bookings: Vec<Value> = bookings_on(&departure)
        .await?
        .iter()
        .filter_map(|booking| {
            let guests: Vec<Value> = coming(booking, filters.held)
                .map(|guest| {
                    json!({
                        "id": guest.id,
                        "name": guest.name(),
                        "is_lead": guest.is_lead,
                        "state": guest.state_at(now),
                        "rate_name": guest.rate_name,
                        "birthday": guest.birthday,
                        "nationality": guest.nationality,
                        "contact_number": guest.contact_number,
                        "whatsapp_number": guest.whatsapp_number,
                    })
                })
                .collect();

            (!guests.is_empty()).then(|| {
                json!({
                    "id": booking.id,
                    "reference": booking.reference,
                    "emergency_contact_name": booking.emergency_contact_name,
                    "emergency_contact_number": booking.emergency_contact_number,
                    "guests": guests,
                })
            })
        })
        .collect();
    let staff: Vec<&str> = departure.staff.iter().map(|person| person.name.as_str()).collect();

    Ok(inertia::render(
        "departures/Guests",
        props! {
            "bookings" => bookings,
            "held" => filters.held,
            "staff" => staff,
            "departure" => &departure,
        },
    ))
}

/// Download the list as a spreadsheet, and record who took it.
pub async fn export(
    Authenticated(actor): Authenticated<User>,
    mut departure: Departure,
    Query(filters): Query<GuestListFilters>,
) -> laravel::Result<Download> {
    departure.load(Departure::tour_package).await?;

    let now = laravel::now().timestamp();
    let mut csv = row([
        "Booking",
        "Name",
        "Lead guest",
        "Seat",
        "Price",
        "Birthday",
        "Nationality",
        "Email",
        "Contact number",
        "WhatsApp number",
        "Address",
        "Emergency contact",
        "Emergency number",
    ]);
    let mut count = 0;

    for booking in &bookings_on(&departure).await? {
        for guest in coming(booking, filters.held) {
            let birthday = guest.birthday.map(|day| day.to_string());
            csv.push_str(&row([
                booking.reference.as_str(),
                &guest.name().unwrap_or_default(),
                if guest.is_lead { "Yes" } else { "" },
                match guest.state_at(now) {
                    SeatState::Confirmed => "Confirmed",
                    _ => "Held",
                },
                guest.rate_name.as_deref().unwrap_or("Standard"),
                birthday.as_deref().unwrap_or_default(),
                guest.nationality.as_deref().unwrap_or_default(),
                guest.email.as_deref().unwrap_or_default(),
                guest.contact_number.as_deref().unwrap_or_default(),
                guest.whatsapp_number.as_deref().unwrap_or_default(),
                guest.address.as_deref().unwrap_or_default(),
                booking.emergency_contact_name.as_deref().unwrap_or_default(),
                booking.emergency_contact_number.as_deref().unwrap_or_default(),
            ]));
            count += 1;
        }
    }

    audit::changed(
        Some(&actor),
        AuditAction::GuestListExported,
        &departure,
        None,
        json!({ "guests": count }),
    )
    .await?;

    let name = format!("guests-{}-{}.csv", departure.tour_package.slug, departure.departs_on);

    // Excel reads the file as UTF-8 only when it starts with this mark, and names here use many alphabets...
    Ok(Download::new(name, format!("\u{feff}{csv}")))
}

/// The departure's bookings in the order they were made, with their guests.
pub async fn bookings_on(departure: &Departure) -> laravel::Result<Vec<Booking>> {
    Booking::query()
        .with(Booking::guests)
        .filter(Booking::departure_id.eq(departure.id))
        .order_by(Booking::id.asc())
        .get()
        .await
}

/// Guests with a seat, starting with the lead guest.
pub fn coming(booking: &Booking, held: bool) -> impl Iterator<Item = &Guest> {
    let now = laravel::now().timestamp();
    let mut guests: Vec<&Guest> = booking
        .guests
        .iter()
        .filter(|guest| match guest.state_at(now) {
            SeatState::Confirmed => true,
            SeatState::Held => held,
            SeatState::Expired | SeatState::Cancelled => false,
        })
        .collect();
    guests.sort_by_key(|guest| (!guest.is_lead, guest.id));

    guests.into_iter()
}

fn row<const N: usize>(values: [&str; N]) -> String {
    let cells = values.map(cell);

    format!("{}\r\n", cells.join(","))
}

/// A spreadsheet runs a value that starts like a formula, and a guest could type one. An apostrophe makes it plain text.
fn cell(value: &str) -> String {
    let is_phone = value
        .chars()
        .all(|letter| letter.is_ascii_digit() || matches!(letter, '+' | '-' | ' ' | '(' | ')'));
    let guard = if value.starts_with(['=', '+', '-', '@', '\t', '\r']) && !is_phone {
        "'"
    } else {
        ""
    };

    format!("\"{guard}{}\"", value.replace('"', "\"\""))
}
