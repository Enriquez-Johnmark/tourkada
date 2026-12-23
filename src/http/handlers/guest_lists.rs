use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::waivers::{self, WaiverState};
use crate::actions::{audit, extras, pickups};
use crate::csv;
use crate::models::{AuditAction, Booking, Departure, Guest, SeatState, User, WaitingListEntry};

#[laravel::query]
pub struct GuestListFilters {
    /// Show guests whose seats are only held, too.
    #[default]
    held: bool,
}

pub async fn show(mut departure: Departure, Query(filters): Query<GuestListFilters>) -> laravel::Result<Page> {
    departure
        .load((Departure::tour_package, Departure::staff, Departure::vehicles))
        .await?;

    let now = laravel::now().timestamp();
    let booked = bookings_on(&departure).await?;
    let signed = waivers::of(&departure.tour_package, &booked).await?;
    let extras: Vec<Value> = extras::count(booked.iter().flat_map(|booking| coming(booking, filters.held)))
        .into_iter()
        .map(|(name, count)| json!({ "name": name, "count": count }))
        .collect();
    let bookings: Vec<Value> = booked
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
                        "extras": names_of(guest),
                        "waiver": signed.state_of(guest),
                        "birthday": guest.birthday.as_deref(),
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
                    "emergency_contact_name": booking.emergency_contact_name.as_deref(),
                    "emergency_contact_number": booking.emergency_contact_number.as_deref(),
                    "guest_request": booking.guest_request.as_deref(),
                    "guests": guests,
                })
            })
        })
        .collect();
    let waiting: Vec<Value> = WaitingListEntry::query()
        .filter(WaitingListEntry::departure_id.eq(departure.id))
        .order_by(WaitingListEntry::asked_at.asc())
        .order_by(WaitingListEntry::id.asc())
        .get()
        .await?
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "email": entry.email,
                "guests": entry.guests,
                "asked_at": entry.asked_at,
                "told_at": entry.told_at,
            })
        })
        .collect();
    let vehicles: Vec<&str> = departure.vehicles.iter().map(|vehicle| vehicle.name.as_str()).collect();
    let staff: Vec<&str> = departure.staff.iter().map(|person| person.name.as_str()).collect();

    Ok(inertia::render(
        "departures/Guests",
        props! {
            "bookings" => bookings,
            "extras" => extras,
            "pickups" => pickups::list(&departure, &booked, filters.held)?,
            "held" => filters.held,
            "staff" => staff,
            "vehicles" => vehicles,
            "waiting" => waiting,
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
    let mut rows = csv::row([
        "Booking",
        "Name",
        "Lead guest",
        "Seat",
        "Price",
        "Extras",
        "Birthday",
        "Nationality",
        "Email",
        "Contact number",
        "WhatsApp number",
        "Address",
        "Emergency contact",
        "Emergency number",
        "Request",
        "Pick-up",
        "Pick-up time",
        "Waiver",
    ]);
    let mut count = 0;

    let booked = bookings_on(&departure).await?;
    let signed = waivers::of(&departure.tour_package, &booked).await?;

    for booking in &booked {
        let pickup = pickups::of(booking, &departure)?;

        for guest in coming(booking, filters.held) {
            let birthday = guest.birthday.as_ref().map(|day| day.0.to_string());
            rows.push_str(&csv::row([
                booking.reference.as_str(),
                &guest.name().unwrap_or_default(),
                if guest.is_lead { "Yes" } else { "" },
                match guest.state_at(now) {
                    SeatState::Confirmed => "Confirmed",
                    _ => "Held",
                },
                guest.rate_name.as_deref().unwrap_or("Standard"),
                &names_of(guest).join(", "),
                birthday.as_deref().unwrap_or_default(),
                guest.nationality.as_deref().unwrap_or_default(),
                guest.email.as_deref().unwrap_or_default(),
                guest.contact_number.as_deref().unwrap_or_default(),
                guest.whatsapp_number.as_deref().unwrap_or_default(),
                guest.address.as_deref().map(String::as_str).unwrap_or_default(),
                booking
                    .emergency_contact_name
                    .as_deref()
                    .map(String::as_str)
                    .unwrap_or_default(),
                booking
                    .emergency_contact_number
                    .as_deref()
                    .map(String::as_str)
                    .unwrap_or_default(),
                booking.guest_request.as_deref().map(String::as_str).unwrap_or_default(),
                booking.pickup_place.as_deref().unwrap_or_default(),
                pickup
                    .as_ref()
                    .and_then(|pickup| pickup.time.as_deref())
                    .unwrap_or_default(),
                match signed.state_of(guest) {
                    Some(WaiverState::Signed) => "Signed",
                    Some(WaiverState::Missing) => "Not signed",
                    None => "",
                },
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

    Ok(csv::download(name, &rows))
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

/// The names of a guest's extras, so the crew knows what to bring.
pub fn names_of(guest: &Guest) -> Vec<&str> {
    guest.extras.iter().map(|extra| extra.name.as_str()).collect()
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
