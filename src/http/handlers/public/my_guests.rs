use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::bookings::{NewGuest, Seats, find_rate};
use crate::actions::online_bookings::{GuestDetails, max_guests};
use crate::actions::{self, atomically, booking_codes, email_accounts, office_alerts};
use crate::countries;
use crate::http::handlers::booking_guests::{GuestForm, save};
use crate::http::handlers::public::bookings::refuse_unreachable;
use crate::http::handlers::public::my_bookings::{self, refuse_past, staying, verified};
use crate::mail::AddressChanged;
use crate::models::{Booking, Extra, ExtraPer, Guest, TourPackage};

#[laravel::input]
#[validate(anyone)]
pub struct MyGuestForm {
    #[validate(required)]
    guest: GuestDetails,
}

pub async fn create(session: Session) -> laravel::Result<Page> {
    let booking = verified(&session).await?.or_abort(403)?;

    Ok(page(&booking, None))
}

/// The seat of a new guest is held until the company confirms it, like every other one.
pub async fn store(session: Session, Valid(form): Valid<MyGuestForm>) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    refuse_past(&booking)?;

    let max_guests = max_guests(&booking.departure)?;

    if staying(&booking).len() >= max_guests {
        invalid!(status => format!("A booking here has up to {max_guests} guests. Contact us for a larger group."));
    }

    if actions::date_changes::active_guests(&booking).is_empty() {
        invalid!(status => "Your seats are no longer held. Contact us before you add a guest.");
    }

    let details = form.guest;
    atomically(async || {
        let guest = actions::bookings::add_guest(
            None,
            booking.id,
            NewGuest {
                rate_name: details.rate_name.clone(),
                extras: details.extras.clone(),
                first_name: details.first_name.clone(),
                last_name: Some(details.last_name.clone()),
                seats: Seats::Hold(None),
                over_capacity_reason: None,
            },
        )
        .await?;
        let mut form = guest_form(details);
        form.rate_name = guest.rate_name.clone();
        save(None, booking.id, guest.id, &form).await?;

        let booking = verified(&session).await?.or_abort(403)?;
        office_alerts::send(
            &booking,
            &booking.departure,
            &format!("Booking {} has another guest", booking.reference),
            "A customer added a guest. The seat is held for a short time, until you confirm the booking.",
        )
        .await
    })
    .await?;
    inertia::flash(
        "toast",
        "Guest added. We hold the seat and write to you when it is confirmed.",
    )?;

    Ok(redirect!(my_bookings::show))
}

pub async fn edit(session: Session, guest: Guest) -> laravel::Result<Page> {
    let booking = verified(&session).await?.or_abort(403)?;
    let guest = own_guest(&booking, &guest)?;

    Ok(page(&booking, Some(guest)))
}

pub async fn update(session: Session, guest: Guest, Valid(form): Valid<MyGuestForm>) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    let guest = own_guest(&booking, &guest)?;
    refuse_past(&booking)?;

    if guest.is_lead {
        refuse_unreachable("guest", &form.guest)?;
    }

    let new_email = form.guest.email.clone();

    // Each change emails the address before it, so nobody may write to one stranger after another through us...
    if guest.is_lead
        && new_email.as_deref() != booking_codes::lead_email(&booking)
        && rate_limit::attempt(&format!("lead-email:{}", booking.id), Limit::per(3, 24.hours()))
            .await?
            .is_err()
    {
        invalid!("guest.email" => "You changed this address several times today. Contact us to change it again.");
    }

    let mut form = guest_form(form.guest);
    // Changing the price is for the office...
    form.rate_name = guest.rate_name.clone();
    save(None, booking.id, guest.id, &form).await?;

    if guest.is_lead
        && let (Some(old), Some(new)) = (booking_codes::lead_email(&booking), new_email)
        && old != new
    {
        // The code came from the old address, so it hears about the change in case someone else read it...
        email_accounts::queue(old, AddressChanged::new(&booking.reference).await?).await?;
        my_bookings::verify(&session, booking.id, new)?;
    }

    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(my_bookings::show))
}

/// Another booking's guest answers 404, the same as one that doesn't exist.
fn own_guest<'a>(booking: &'a Booking, guest: &Guest) -> laravel::Result<&'a Guest> {
    booking
        .guests
        .iter()
        .find(|own| own.id == guest.id && own.cancelled_at.is_none())
        .or_abort(404)
}

fn guest_form(details: GuestDetails) -> GuestForm {
    GuestForm {
        first_name: details.first_name,
        last_name: Some(details.last_name),
        birthday: Some(details.birthday),
        address: details.address,
        nationality: Some(details.nationality),
        email: details.email,
        contact_number: details.contact_number,
        whatsapp_number: details.whatsapp_number,
        rate_name: details.rate_name,
    }
}

/// Those for the whole booking belong to its lead guest, who is there already.
fn extras_for_guests(package: &TourPackage) -> Vec<&Extra> {
    package
        .extras
        .iter()
        .filter(|extra| extra.per == ExtraPer::Guest)
        .collect()
}

fn page(booking: &Booking, guest: Option<&Guest>) -> Page {
    let countries = countries::codes();
    // On a boat of their own, the group doesn't choose the price of the next guest...
    let rates = match booking.departure.boat_rate(staying(booking).len()) {
        Some(next) => vec![next],
        None => booking.rates.to_vec(),
    };

    inertia::render(
        "public/MyGuest",
        props! {
            "reference" => &booking.reference,
            "rates" => rates
                .iter()
                .map(|rate| {
                    let discount = booking.discount_on(rate.price_centavos);

                    json!({ "name": rate.name, "price_centavos": rate.price_centavos - discount })
                })
                .collect::<Vec<_>>(),
            // Only the office changes these for a guest who is there already...
            "extras" => if guest.is_none() { extras_for_guests(&booking.departure.tour_package) } else { Vec::new() },
            "guest" => guest.map(|guest| json!({
                "id": guest.id,
                "is_lead": guest.is_lead,
                "first_name": guest.first_name,
                "last_name": guest.last_name,
                "birthday": guest.birthday.as_deref(),
                "nationality": guest.nationality,
                "address": guest.address.as_deref(),
                "email": guest.email,
                "contact_number": guest.contact_number,
                "whatsapp_number": guest.whatsapp_number,
                "price_centavos": find_rate(&booking.rates, guest.rate_name.as_deref()).map(|rate| rate.price_centavos),
            })),
            "countries" => countries,
        },
    )
}
