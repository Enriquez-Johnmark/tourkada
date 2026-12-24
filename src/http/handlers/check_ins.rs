use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::SignedDuration;
use serde_json::{Value, json};

use crate::actions::waivers::{self, Signed};
use crate::actions::{self, payments, pickups};
use crate::http::handlers::guest_lists::{bookings_on, coming, names_of};
use crate::http::handlers::rooms;
use crate::models::{
    Booking, CheckInPolicy, Departure, Guest, Mark, PaymentStatus, PortalPolicy, Room, User, VehicleKind,
};

/// The page a guide uses at the meeting point. It leaves out birthdays, addresses, emails and prices, which stay in the
/// office. Only the driver of a ride sees where to pick its guests up and drop them off (D-145).
pub async fn show(Authenticated(user): Authenticated<User>, mut departure: Departure) -> laravel::Result<Page> {
    user.authorize(CheckInPolicy::open, &departure).await?;
    departure.load((Departure::tour_package, Departure::vehicles)).await?;

    let mut booked = bookings_on(&departure).await?;
    booked.load((Booking::payments, Booking::departure)).await?;
    let takes_money = payments::takes().await?;
    let rooms = actions::rooms::of(&departure).await?;
    let signed = waivers::of(&departure.tour_package, &booked).await?;
    let mut bookings: Vec<Value> = Vec::new();

    for booking in &booked {
        bookings.extend(listed(booking, &rooms, &signed, takes_money).await?);
    }

    let package = &departure.tour_package;
    let has_boat = departure
        .vehicles
        .iter()
        .any(|vehicle| vehicle.kind == VehicleKind::Boat);
    let needs_passenger_list = has_boat && user.can(CheckInPolicy::list_passengers, &departure).await?;

    Ok(inertia::render(
        "departures/CheckIn",
        props! {
            "needs_passenger_list" => needs_passenger_list,
            "bookings" => bookings,
            // A ride picks up one group, and says more about it...
            "pickups" => if departure.is_ride() { None } else { pickups::list(&departure, &booked, false)? },
            "ride" => booked
                .iter()
                .find(|booking| coming(booking, false).next().is_some())
                .and_then(|booking| pickups::ride_of(booking, &departure)),
            "cash" => cash_of(&booked),
            "is_open" => departure.takes_check_ins()?,
            "kept_until" => departure.kept_until()?,
            "taken_at" => laravel::now().timestamp(),
            "is_manager" => user.can(PortalPolicy::manage_packages, ()).await?,
            "trip" => json!({
                "id": departure.id,
                "title": package.title,
                "status": departure.status,
                "departs_on": departure.departs_on,
                "departure_time": departure.departure_time,
                "time_zone": departure.time_zone,
                "meeting_point": package.meeting_point,
                "check_in_info": package.check_in_info,
                "briefing_info": package.briefing_info,
                "vehicles": departure.vehicles.iter().map(|vehicle| &vehicle.name).collect::<Vec<_>>(),
            }),
        },
    ))
}

/// How much each person took at the meeting point, to count when they hand it over. Needs the payments.
fn cash_of(bookings: &[Booking]) -> Vec<Value> {
    let mut takers: BTreeMap<&str, i64> = BTreeMap::new();

    for payment in bookings.iter().flat_map(|booking| booking.payments.iter()) {
        if payment.phone_key.is_some() {
            *takers
                .entry(payment.added_by.as_deref().unwrap_or_default())
                .or_default() += payment.amount_centavos;
        }
    }

    takers
        .into_iter()
        .map(|(name, amount_centavos)| json!({ "name": name, "amount_centavos": amount_centavos }))
        .collect()
}

/// What field staff may know about a booking, if anyone on it is coming. Needs the guests, the payments and the
/// departure.
pub async fn listed(
    booking: &Booking,
    rooms: &[Room],
    signed: &Signed,
    takes_money: bool,
) -> laravel::Result<Option<Value>> {
    let guests: Vec<Value> = coming(booking, false)
        .map(|guest| {
            json!({
                "id": guest.id,
                "name": guest.name(),
                "is_lead": guest.is_lead,
                "extras": names_of(guest),
                "waiver": signed.state_of(guest),
                "room": rooms::room_of(guest, rooms).map(|room| &room.name),
                "contact_number": guest.contact_number,
                "whatsapp_number": guest.whatsapp_number,
                "mark": guest.mark(),
                "no_show_override_reason": guest.no_show_override_reason,
            })
        })
        .collect();

    if guests.is_empty() {
        return Ok(None);
    }

    let waiver_url = if signed.is_missing_on(booking) {
        Some(waivers::sign_url(booking).await?)
    } else {
        None
    };

    let waiting: i64 = booking
        .payments
        .iter()
        .filter(|payment| payment.status == PaymentStatus::Waiting)
        .map(|payment| payment.amount_centavos)
        .sum();
    let left = payments::left_at_check_in(booking)?;
    let balance = (takes_money && left > 0).then(|| {
        json!({
            "left_centavos": left,
            "waiting_centavos": waiting,
            "exception_reason": booking.balance_exception_reason,
        })
    });

    Ok(Some(json!({
        "id": booking.id,
        "reference": booking.reference,
        "balance": balance,
        "emergency_contact_name": booking.emergency_contact_name.as_deref(),
        "emergency_contact_number": booking.emergency_contact_number.as_deref(),
        "guest_request": booking.guest_request.as_deref(),
        "waiver_url": waiver_url,
        "guests": guests,
    })))
}

#[laravel::input]
#[validate(authorize(CheckInPolicy::mark, route))]
pub struct CheckInForm {
    /// Nothing takes the mark away.
    mark: Option<Mark>,
    /// How many milliseconds ago the phone took it, when it had no signal.
    #[serde(default)]
    #[validate(between(0, 2_592_000_000))]
    ago: i64,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    guest: Guest,
    Valid(form): Valid<CheckInForm>,
) -> laravel::Result<Redirect> {
    actions::check_ins::mark(&actor, guest.id, form.mark, SignedDuration::from_millis(form.ago)).await?;

    Ok(Redirect::back())
}
