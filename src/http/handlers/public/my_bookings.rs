use std::collections::BTreeMap;

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::{Timestamp, ToSpan};
use laravel::url;
use laravel::validation::{ValidRequest, invalid};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions;
use crate::actions::bookings::{Details, RideAddresses, guest_label};
use crate::actions::payments::{self, Money};
use crate::actions::{booking_codes, date_changes, invoices, move_requests, pickups, tickets, waivers};
use crate::http::handlers;
use crate::models::{Booking, Departure, Guest, MoveRequest, SeatState};
use crate::rules::PhoneNumber;
use crate::{connection, philippine_time, tenancy};

/// The booking this browser opened with its reference and a last name.
const OPENED: &str = "my_booking";

/// How long a code opens the details for.
const VERIFIED_HOURS: i64 = 1;

#[derive(Serialize, Deserialize)]
struct Opened {
    booking_id: u64,
    /// The address whose owner entered a code, and until when that counts.
    verified: Option<(String, Timestamp)>,
}

#[laravel::query]
pub struct FindQuery {
    /// A link in an email fills it in.
    #[default]
    reference: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct FindForm {
    #[validate(required, max_length(20), label = "booking reference")]
    reference: String,
    #[validate(required, max_length(100), label = "last name")]
    last_name: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct DetailsForm {
    /// A trip needs one, and a ride doesn't.
    #[validate(max_length(150), label = "name")]
    emergency_contact_name: Option<String>,
    #[validate(max_length(40), PhoneNumber, label = "contact number")]
    emergency_contact_number: Option<String>,
    #[validate(max_length(1000), label = "request")]
    guest_request: Option<String>,
    #[validate(max_length(100), label = "pick-up")]
    pickup_place: Option<String>,
    #[validate(max_length(300), label = "pick-up")]
    pickup_address: Option<String>,
    #[validate(max_length(300), label = "drop-off")]
    dropoff_address: Option<String>,
    #[validate(max_length(20), label = "flight number")]
    flight_number: Option<String>,
}

impl DetailsForm {
    fn check(&self, is_ride: bool) -> laravel::Result<()> {
        if is_ride {
            if self.pickup_address.is_none() {
                invalid!(pickup_address => "Say where we pick you up.");
            }

            return Ok(());
        }

        if self.emergency_contact_name.is_none() {
            invalid!(emergency_contact_name => "Enter a name.");
        }

        if self.emergency_contact_number.is_none() {
            invalid!(emergency_contact_number => "Enter a number we can call.");
        }

        Ok(())
    }
}

/// Each request emails the office, so one booking can send only a few.
pub async fn limit_requests(booking: &Booking) -> laravel::Result<()> {
    if rate_limit::attempt(&format!("booking-requests:{}", booking.id), Limit::per(10, 1.hour()))
        .await?
        .is_err()
    {
        invalid!(status => "You sent several requests already. Wait a while, or contact us.");
    }

    Ok(())
}

/// The form to find a booking, or what this browser may see of the one it found.
pub async fn show(session: Session, Query(query): Query<FindQuery>) -> laravel::Result<Response> {
    let wanted = tidy(&query.reference);
    let booking = opened(&session)
        .await?
        .filter(|booking| wanted.is_empty() || booking.reference == wanted);
    let Some(booking) = booking else {
        return Ok(inertia::render("public/FindBooking", props! { "reference" => wanted }).into_response());
    };
    let is_verified = is_verified(&session, &booking);
    let page = if is_verified {
        everything(&booking).await?
    } else {
        json!({
            "guests": in_order(&booking).into_iter().map(masked_guest).collect::<Vec<_>>(),
            "code_goes_to": booking_codes::lead_email(&booking).map(masked_email),
        })
    };

    Ok(inertia::render(
        "public/MyBooking",
        props! {
            "is_verified" => is_verified,
            "reference" => &booking.reference,
            "state" => booking.state(),
            "held_until" => held_until(&booking),
            "trip" => trip(&booking.departure),
            "details" => page,
        },
    )
    .into_response())
}

pub async fn store(session: Session, input: ValidRequest<FindForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let reference = tidy(&form.reference);

    // Someone who guesses is stopped by either count, from one place or from many...
    for (key, limit) in [
        (
            format!("find-booking:{}", connection::of(&request)),
            Limit::per(10, 15.minutes()),
        ),
        (
            format!("find-booking:{}:{reference}", tenancy::company().await?.id),
            Limit::per(20, 1.hour()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(reference => "There were too many tries. Wait a while, or contact us.");
        }
    }

    let booking = Booking::query()
        .with(Booking::guests)
        .filter(Booking::reference.eq(&reference))
        .first()
        .await?
        .filter(|booking| has_last_name(booking, &form.last_name));
    let Some(booking) = booking else {
        invalid!(reference => "We found no booking with this reference and last name. Check both, or contact us.");
    };
    remember(&session, booking.id);

    Ok(redirect!(show))
}

/// Forget the booking, for someone on a shared computer.
pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    session.forget(OPENED);
    session.forget(super::bookings::BOOKED);
    inertia::clear_history()?;

    Ok(redirect!(show))
}

pub async fn update(session: Session, Valid(form): Valid<DetailsForm>) -> laravel::Result<Redirect> {
    let booking = verified(&session).await?.or_abort(403)?;
    refuse_past(&booking)?;
    let is_ride = booking.departure.is_ride();
    form.check(is_ride)?;
    let has_new_ride = is_ride
        && (form.pickup_address.as_ref() != booking.pickup_address.as_deref()
            || form.dropoff_address.as_ref() != booking.dropoff_address.as_deref()
            || form.flight_number.as_ref() != booking.flight_number.as_deref());

    if form.guest_request.as_ref() != booking.guest_request.as_deref()
        || form.pickup_place != booking.pickup_place
        || has_new_ride
    {
        limit_requests(&booking).await?;
    }

    actions::bookings::change_details(
        None,
        booking.id,
        Details {
            emergency_contact_name: form.emergency_contact_name,
            emergency_contact_number: form.emergency_contact_number,
            guest_request: form.guest_request,
            pickup_place: form.pickup_place,
            ride: is_ride.then_some(RideAddresses {
                pickup_address: form.pickup_address,
                dropoff_address: form.dropoff_address,
                flight_number: form.flight_number,
            }),
            office: None,
        },
    )
    .await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(show))
}

/// Open the limited view of a booking in this browser.
pub fn remember(session: &Session, booking_id: u64) {
    session.put(
        OPENED,
        Opened {
            booking_id,
            verified: None,
        },
    );
}

/// Open everything, because someone entered the code that went to this address.
pub fn verify(session: &Session, booking_id: u64, email: String) -> laravel::Result<()> {
    session.regenerate()?;
    session.put(
        OPENED,
        Opened {
            booking_id,
            verified: Some((email, laravel::now().timestamp() + VERIFIED_HOURS.hours())),
        },
    );

    Ok(())
}

/// The booking this browser found, with its guests, departure and package.
pub async fn opened(session: &Session) -> laravel::Result<Option<Booking>> {
    let Some(opened) = session.get::<Opened>(OPENED) else {
        return Ok(None);
    };

    Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::invoices,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(Booking::id.eq(opened.booking_id))
        .first()
        .await
}

/// The booking whose details this browser may see and change.
pub async fn verified(session: &Session) -> laravel::Result<Option<Booking>> {
    Ok(opened(session).await?.filter(|booking| is_verified(session, booking)))
}

/// A code counts only while the booking still has the address that received it.
fn is_verified(session: &Session, booking: &Booking) -> bool {
    session
        .get::<Opened>(OPENED)
        .filter(|opened| opened.booking_id == booking.id)
        .and_then(|opened| opened.verified)
        .is_some_and(|(email, until)| {
            until > laravel::now().timestamp() && booking_codes::lead_email(booking) == Some(&email)
        })
}

/// Customers change nothing after the trip has left or was called off.
pub fn refuse_past(booking: &Booking) -> laravel::Result<()> {
    if !booking.departure.is_upcoming()? || booking.state() == SeatState::Cancelled {
        invalid!(status => "This booking can't be changed any more. Contact us.");
    }

    Ok(())
}

/// Every guest: the lead first, and whoever cancelled last.
fn in_order(booking: &Booking) -> Vec<&Guest> {
    let mut guests: Vec<&Guest> = booking.guests.iter().collect();
    guests.sort_by_key(|guest| (guest.cancelled_at.is_some(), !guest.is_lead, guest.id));

    guests
}

/// Everyone who still comes, with the lead guest first.
pub fn staying(booking: &Booking) -> Vec<&Guest> {
    in_order(booking)
        .into_iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .collect()
}

/// What each guest owes when they cancel today, as staff see it.
pub async fn fees(booking: &Booking) -> laravel::Result<BTreeMap<u64, i64>> {
    let is_free = date_changes::waiting_for(booking.id).await?.is_some();
    let today = philippine_time::today()?;

    staying(booking)
        .into_iter()
        .map(|guest| {
            let fee = if is_free {
                0
            } else {
                booking.fee_for(guest, booking.departure.departs_on, today)?
            };

            Ok((guest.id, fee))
        })
        .collect()
}

pub fn trip(departure: &Departure) -> Value {
    json!({
        "title": departure.tour_package.title,
        "slug": departure.tour_package.slug,
        "is_ride": departure.is_ride(),
        "departs_on": departure.departs_on,
        "last_day": departure.last_day(),
        "departure_time": departure.departure_time,
        "time_zone": departure.time_zone,
        "meeting_point": departure.tour_package.meeting_point,
        "check_in_info": departure.tour_package.check_in_info,
        "status": departure.status,
    })
}

async fn everything(booking: &Booking) -> laravel::Result<Value> {
    let now = laravel::now().timestamp();
    let departure = &booking.departure;
    let state = booking.state();
    let can_change = departure.is_upcoming()? && state != SeatState::Cancelled;
    let is_open = departure.takes_bookings()? && can_change;
    let is_going = tickets::is_valid(booking)?;
    let question = date_changes::waiting_for(booking.id).await?;
    let answer_url = match &question {
        Some(question) => Some(url::signed_route(
            handlers::date_changes::show,
            (tenancy::company().await?.slug, question.id),
        )?),
        None => None,
    };
    let moving = match move_requests::pending(booking.id).await? {
        Some(mut request) => {
            request.load(MoveRequest::departure).await?;

            Some(json!({
                "departs_on": request.departure.departs_on,
                "departure_time": request.departure.departure_time,
                "time_zone": request.departure.time_zone,
                "asked_on": request.asked_on,
                "total_centavos": move_requests::total_with(booking, &request.rates),
            }))
        }
        None => None,
    };
    let guests: Vec<Value> = in_order(booking)
        .into_iter()
        .map(|guest| {
            json!({
                "id": guest.id,
                "is_lead": guest.is_lead,
                "name": guest_label(guest),
                "state": guest.state_at(now),
                "rate_name": guest.rate_name,
                "price_centavos": guest.price_centavos,
                "discount_centavos": booking.discount_on(guest.price_centavos),
                "extras": guest.extras,
                "cancellation_fee_centavos": guest.cancellation_fee_centavos,
                "birthday": guest.birthday.as_deref(),
                "nationality": guest.nationality,
                "email": guest.email,
                "contact_number": guest.contact_number,
                "whatsapp_number": guest.whatsapp_number,
                "address": guest.address.as_deref(),
            })
        })
        .collect();
    let cancelling = handlers::bookings::cancellation_requests(booking, departure.departs_on)
        .await?
        .into_iter()
        .find(|request| request["status"] == "pending");

    Ok(json!({
        "guests": guests,
        "total_centavos": booking.total(),
        "emergency_contact_name": booking.emergency_contact_name.as_deref(),
        "emergency_contact_number": booking.emergency_contact_number.as_deref(),
        "guest_request": booking.guest_request.as_deref(),
        "pickup": pickups::of(booking, departure)?,
        "pickups": pickups::offered(departure)?,
        "ride": pickups::ride_of(booking, departure),
        "can_change": can_change,
        "can_add": is_open && !departure.is_ride() && departure.booking_cutoff()? > now,
        "can_move": is_open && departure.boat_id.is_none() && !date_changes::active_guests(booking).is_empty(),
        "answer_url": answer_url,
        "ticket_url": if is_going { Some(tickets::link(booking).await?) } else { None },
        "group_chat_url": departure.group_chat_url.as_ref().filter(|_| is_going),
        "waiver_url": waivers::link(booking).await?,
        "pay_url": payments::link(booking).await?,
        "money": Money::of(booking)?,
        "receipt_url": invoices::receipt_link(booking).await?,
        "invoice": invoice(booking).await?,
        "local_fees": departure.tour_package.local_fees,
        "moving": moving,
        "cancelling": cancelling,
        "days_left_when_moved": booking.days_left_when_moved,
        "terms": json!({
            "booking_terms": booking.booking_terms,
            "cancellation_policy": booking.cancellation_policy,
            "cancellation_fees": booking.cancellation_fees,
            "non_refundable_centavos": booking.non_refundable_centavos,
        }),
    }))
}

/// Whose name goes on the invoice, and its number once the company wrote it. Nothing while there is nothing to say.
async fn invoice(booking: &Booking) -> laravel::Result<Option<Value>> {
    let can_ask = invoices::can_ask(booking).await?;

    if !can_ask && (booking.invoices.is_empty() || !invoices::are_kept().await?) {
        return Ok(None);
    }

    Ok(Some(json!({
        "can_ask": can_ask,
        "buyer": invoices::buyer_of(booking).as_ref().map(handlers::invoices::shown),
        "lines": booking
            .invoices
            .iter()
            .map(|invoice| json!({ "number": invoice.number, "issued_on": invoice.issued_on }))
            .collect::<Vec<_>>(),
    })))
}

fn held_until(booking: &Booking) -> Option<Timestamp> {
    booking
        .guests
        .iter()
        .filter(|guest| guest.state_at(laravel::now().timestamp()) == SeatState::Held)
        .filter_map(|guest| guest.held_until)
        .min()
}

/// Enough for the guests to recognize themselves, and for nobody else to learn who travels.
fn masked_guest(guest: &Guest) -> Value {
    json!({
        "name": masked_name(guest),
        "state": guest.state_at(laravel::now().timestamp()),
    })
}

fn masked_name(guest: &Guest) -> String {
    match guest.name() {
        Some(name) => name.split_whitespace().map(masked).collect::<Vec<_>>().join(" "),
        None => guest_label(guest),
    }
}

fn masked_email(email: &str) -> String {
    let (name, domain) = email.split_once('@').unwrap_or((email, ""));

    format!("{}@{}", masked(name), masked(domain))
}

/// The first letter, and always the same number of dots, so the length says nothing.
fn masked(word: &str) -> String {
    word.chars().take(1).chain("•••".chars()).collect()
}

/// A reference as someone may type it, with spaces, dashes or small letters.
pub fn tidy(reference: &str) -> String {
    reference
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_uppercase()
}

fn has_last_name(booking: &Booking, last_name: &str) -> bool {
    let wanted = last_name.trim().to_lowercase();

    booking
        .guests
        .iter()
        .filter_map(|guest| guest.last_name.as_ref())
        .any(|name| name.trim().to_lowercase() == wanted)
}
