use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions;
use crate::actions::bookings::Details;
use crate::actions::{date_changes, pickups};
use crate::http::handlers::bookings::{self, DepartureFilters};
use crate::http::handlers::date_changes::question as question_of;
use crate::models::{Booking, Departure, Guest, PortalPolicy, SeatState, User};
use crate::philippine_time;
use crate::rules::PhoneNumber;

#[laravel::query]
pub struct AgentBookingFilters {
    #[default]
    search: String,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::book_as_agent))]
pub struct DetailsForm {
    #[validate(max_length(150))]
    emergency_contact_name: Option<String>,
    #[validate(max_length(40), PhoneNumber)]
    emergency_contact_number: Option<String>,
    #[validate(max_length(1000), label = "request")]
    guest_request: Option<String>,
    #[validate(max_length(100), label = "pick-up")]
    pickup_place: Option<String>,
}

pub async fn index(
    Authenticated(agent): Authenticated<User>,
    Query(filters): Query<AgentBookingFilters>,
) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let mut query = Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .filter(Booking::agent_id.eq(agent.id));

    if !search.is_empty() {
        query = query.filter(bookings::matches(search));
    }

    let bookings = query
        .order_by(Booking::id.desc())
        .paginate(25)
        .await?
        .with_query_string()
        .map(|booking| bookings::summary(&booking));

    Ok(inertia::render(
        "agent/Bookings",
        props! { "bookings" => bookings, "search" => search },
    ))
}

pub async fn create(Query(filters): Query<DepartureFilters>) -> laravel::Result<Page> {
    let choices = bookings::departures_on_sale(filters, false).await?;
    let departures = choices.departures.map(|departure| {
        let taken = choices.seats.get(&departure.id).copied().unwrap_or_default();

        json!({
            "id": departure.id,
            "title": departure.tour_package.title,
            "departs_on": departure.departs_on,
            "departure_time": departure.departure_time,
            "time_zone": departure.time_zone,
            "price_centavos": departure.price_centavos(),
            "seats_left": i64::from(departure.capacity) - taken.total(),
        })
    });

    Ok(inertia::render(
        "agent/ChooseDeparture",
        props! { "departures" => departures, "from" => choices.from, "today" => choices.today },
    ))
}

/// It leaves out what the office keeps to itself, such as why a Manager went over capacity.
pub async fn show(mut booking: Booking) -> laravel::Result<Page> {
    booking
        .load((
            Booking::guests,
            Booking::affiliate_code,
            Booking::departure.with(Departure::tour_package),
        ))
        .await?;

    let now = laravel::now().timestamp();
    let departure = &*booking.departure;
    let state = booking.state();
    let is_upcoming = departure.is_upcoming()?;
    let question = date_changes::waiting_for(booking.id).await?;
    let mut guests: Vec<&Guest> = booking.guests.iter().collect();
    guests.sort_by_key(|guest| (guest.cancelled_at.is_some(), !guest.is_lead, guest.id));
    let guests: Vec<Value> = guests
        .into_iter()
        .map(|guest| {
            json!({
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
                "rate_name": guest.rate_name,
                "price_centavos": guest.price_centavos,
                "discount_centavos": booking.discount_on(guest.price_centavos),
                "extras": guest.extras,
                "held_until": guest.held_until,
                "state": guest.state_at(now),
                "cancelled_at": guest.cancelled_at,
                "cancellation_fee_centavos": guest.cancellation_fee_centavos,
            })
        })
        .collect();

    let today = philippine_time::today()?;
    let fees = booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .map(|guest| {
            Ok((
                guest.id.to_string(),
                match question {
                    Some(_) => 0,
                    None => booking.fee_for(guest, departure.departs_on, today)?,
                },
            ))
        })
        .collect::<laravel::Result<BTreeMap<String, i64>>>()?;

    Ok(inertia::render(
        "agent/Booking",
        props! {
            "guests" => guests,
            "requests" => bookings::discount_requests(&booking).await?,
            "state" => state,
            "can_edit" => is_upcoming && state != SeatState::Cancelled,
            "can_add" => departure.takes_bookings()? && state != SeatState::Cancelled && departure.booking_cutoff()? > now,
            "can_cancel" => is_upcoming && state != SeatState::Cancelled && !booking.has_confirmed_guest(),
            "can_ask_to_cancel" => is_upcoming && booking.has_confirmed_guest(),
            "cancellation_requests" => bookings::cancellation_requests(&booking, departure.departs_on).await?,
            "fees" => fees,
            "question" => question.as_ref().map(question_of),
            "departure" => trip(departure),
            "pickup" => pickups::of(&booking, departure)?,
            "pickups" => pickups::offered(departure)?,
            "booking" => json!({
                "id": booking.id,
                "reference": booking.reference,
                "affiliate_code": booking.affiliate_code.as_ref().map(|code| &code.code),
                "code_discount": booking.code_discount,
                "approved_discount": booking.approved_discount,
                "emergency_contact_name": booking.emergency_contact_name.as_deref(),
                "emergency_contact_number": booking.emergency_contact_number.as_deref(),
                "guest_request": booking.guest_request.as_deref(),
                "booking_terms": booking.booking_terms,
                "cancellation_policy": booking.cancellation_policy,
                "cancellation_fees": booking.cancellation_fees,
                "non_refundable_centavos": booking.non_refundable_centavos,
            }),
        },
    ))
}

pub async fn update(
    Authenticated(agent): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<DetailsForm>,
) -> laravel::Result<Redirect> {
    actions::bookings::change_details(
        Some(&agent),
        booking.id,
        Details {
            emergency_contact_name: form.emergency_contact_name,
            emergency_contact_number: form.emergency_contact_number,
            guest_request: form.guest_request,
            pickup_place: form.pickup_place,
            ride: None,
            office: None,
        },
    )
    .await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(show, &booking))
}

/// What an agent may know about a departure. Needs the package.
pub fn trip(departure: &Departure) -> Value {
    json!({
        "id": departure.id,
        "title": departure.tour_package.title,
        "status": departure.status,
        "departs_on": departure.departs_on,
        "departure_time": departure.departure_time,
        "time_zone": departure.time_zone,
        "meeting_point": departure.tour_package.meeting_point,
        "cancellation_reason": departure.cancellation_reason,
    })
}
