use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::bookings::{NO_RATE, NewGuest, find_rate, guest_label};
use crate::actions::{self, atomically, audit, seats};
use crate::countries;
use crate::http::handlers::bookings::{self, SeatStatus};
use crate::models::{AuditAction, BirthDate, Booking, Departure, Extra, ExtraPer, Guest, PortalPolicy, User};
use crate::rules::{Birthday, Country, PhoneNumber};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NewGuestForm {
    #[validate(max_length(100))]
    first_name: Option<String>,
    #[validate(max_length(100))]
    last_name: Option<String>,
    #[validate(max_length(60), label = "price")]
    rate_name: Option<String>,
    #[validate(required)]
    status: SeatStatus,
    #[validate(date_format("%Y-%m-%dT%H:%M"), label = "deadline")]
    hold_until: Option<String>,
    #[validate(max_length(500), label = "reason")]
    over_capacity_reason: Option<String>,
}

#[laravel::input(fills = Guest)]
#[validate(authorize(PortalPolicy::edit_guests))]
pub struct GuestForm {
    #[validate(max_length(100))]
    pub first_name: Option<String>,
    #[validate(max_length(100))]
    pub last_name: Option<String>,
    #[validate(Birthday)]
    pub birthday: Option<BirthDate>,
    #[validate(max_length(500))]
    pub address: Option<String>,
    #[validate(Country)]
    pub nationality: Option<String>,
    #[transform(lowercase)]
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(40), PhoneNumber)]
    pub contact_number: Option<String>,
    #[validate(max_length(40), PhoneNumber, label = "WhatsApp number")]
    pub whatsapp_number: Option<String>,
    #[validate(max_length(60), label = "price")]
    pub rate_name: Option<String>,
}

pub async fn create(mut booking: Booking) -> laravel::Result<Page> {
    booking
        .load((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .await?;

    Ok(inertia::render(
        "bookings/AddGuest",
        props! {
            "state" => booking.state(),
            "seats" => seats::taken_on(&booking.departure).await?,
            "is_open" => booking.departure.takes_bookings()?,
            "can_hold" => booking.departure.booking_cutoff()? > laravel::now().timestamp(),
            "departure" => &*booking.departure,
            "booking" => booking.without_relations(),
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<NewGuestForm>,
) -> laravel::Result<Redirect> {
    if form.first_name.is_some() && form.last_name.is_none() {
        invalid!(last_name => ONE_NAME);
    }

    actions::bookings::add_guest(
        Some(&actor),
        booking.id,
        NewGuest {
            rate_name: form.rate_name,
            extras: Vec::new(),
            first_name: form.first_name,
            last_name: form.last_name,
            seats: form.status.seats(form.hold_until.as_deref())?,
            over_capacity_reason: form.over_capacity_reason,
        },
    )
    .await?;

    inertia::flash("toast", "Guest added.")?;

    Ok(redirect!(bookings::show, &booking))
}

pub async fn edit(mut booking: Booking, guest: Guest) -> laravel::Result<Page> {
    booking.load(Booking::departure.with(Departure::tour_package)).await?;
    // What the guest has stays in the list, even when the package no longer offers it...
    let mut offered: Vec<Extra> = guest.extras.to_vec();
    offered.extend(
        booking
            .departure
            .tour_package
            .extras
            .iter()
            .filter(|extra| extra.per == ExtraPer::Guest || guest.is_lead)
            .filter(|extra| guest.extras.iter().all(|own| own.name != extra.name))
            .cloned(),
    );

    Ok(edit_page(&booking, &guest, "/bookings", Some(offered)))
}

/// `base` is where the person's bookings live: Managers and agents have pages of their own. `extras` are the ones to
/// choose from, for someone who may change the price.
pub fn edit_page(booking: &Booking, guest: &Guest, base: &str, extras: Option<Vec<Extra>>) -> Page {
    let countries = countries::codes();
    // On a boat of their own, the prices of a group only change when someone leaves or joins...
    let rates = if extras.is_some() && booking.departure.boat_id.is_some() {
        Vec::new()
    } else {
        booking.rates.to_vec()
    };

    inertia::render(
        "bookings/EditGuest",
        props! {
            "booking" => json!({ "id": booking.id, "reference": booking.reference, "rates": rates }),
            "guest" => json!({
                "id": guest.id,
                "is_lead": guest.is_lead,
                "first_name": guest.first_name,
                "last_name": guest.last_name,
                "birthday": guest.birthday.as_deref(),
                "address": guest.address.as_deref(),
                "nationality": guest.nationality,
                "email": guest.email,
                "contact_number": guest.contact_number,
                "whatsapp_number": guest.whatsapp_number,
                "rate_name": guest.rate_name,
                "extras": guest.extras,
                "cancelled_at": guest.cancelled_at,
            }),
            "countries" => countries,
            "base" => base,
            "can_change_price" => extras.is_some(),
            "extras" => extras.unwrap_or_default(),
        },
    )
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    guest: Guest,
    Valid(form): Valid<GuestForm>,
) -> laravel::Result<Redirect> {
    save(Some(&actor), booking.id, guest.id, &form).await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(bookings::show, &booking))
}

/// Nobody is the actor when the customer changes it themselves.
pub async fn save(actor: Option<&User>, booking_id: u64, guest_id: u64, form: &GuestForm) -> laravel::Result<()> {
    if form.first_name.is_some() && form.last_name.is_none() {
        invalid!(last_name => ONE_NAME);
    }

    atomically(async || {
        let (departure, booking) = actions::bookings::lock(booking_id).await?;
        let before = booking
            .guests
            .iter()
            .find(|other| other.id == guest_id)
            .cloned()
            .or_abort(404)?;

        if before.cancelled_at.is_some() {
            invalid!(status => "This guest is cancelled, so their details can't change.");
        }

        if before.is_lead && form.last_name.is_none() {
            invalid!(last_name => "The lead guest needs a name.");
        }

        if before.is_lead && form.email.is_none() && form.contact_number.is_none() {
            invalid!(email => "The lead guest needs an email address or a contact number.");
        }

        // The prices on a boat depend on each other, so they only change when someone leaves or joins...
        let rate_name = match departure.boat_id {
            Some(_) => &before.rate_name,
            None => &form.rate_name,
        };
        let Some(rate) = find_rate(&booking.rates, rate_name.as_deref()) else {
            invalid!(rate_name => NO_RATE);
        };
        let mut after = before.clone();
        update!(after {
            rate_name: rate.name.clone(),
            price_centavos: rate.price_centavos,
            ..form
        })
        .await?;

        if booking.guest_details_deleted_at.is_some() {
            let mut booking = booking.clone();
            update!(booking {
                guest_details_deleted_at: None::<laravel::time::Timestamp>
            })
            .await?;
        }

        match changes(&before, &after) {
            Some((old, new)) => audit::changed(actor, AuditAction::GuestUpdated, &booking, Some(old), new).await,
            None => Ok(()),
        }
    })
    .await
}

/// What the booking's history keeps about a changed guest. It says which personal details changed, but not to what,
/// because history is never deleted and a guest may ask us to delete their details.
fn changes(before: &Guest, after: &Guest) -> Option<(Value, Value)> {
    let (mut old, mut new) = (json!({}), json!({}));
    let details: Vec<&str> = [
        ("birthday", before.birthday != after.birthday),
        ("address", before.address != after.address),
        ("nationality", before.nationality != after.nationality),
        ("email", before.email != after.email),
        ("contact_number", before.contact_number != after.contact_number),
        ("whatsapp_number", before.whatsapp_number != after.whatsapp_number),
    ]
    .into_iter()
    .filter_map(|(name, changed)| changed.then_some(name))
    .collect();

    if before.rate_name != after.rate_name {
        old["rate"] = json!(before.rate_name);
        new["rate"] = json!(after.rate_name);
    }

    if before.price_centavos != after.price_centavos {
        old["price_centavos"] = json!(before.price_centavos);
        new["price_centavos"] = json!(after.price_centavos);
    }

    if !details.is_empty() {
        new["details_changed"] = json!(details);
    }

    if before.name() != after.name() {
        old["guest"] = json!(before.name());
    } else if new == json!({}) {
        return None;
    }

    new["guest"] = json!(guest_label(after));

    Some((old, new))
}

pub const ONE_NAME: &str = "Enter the last name. If the guest has only one name, enter it here.";
