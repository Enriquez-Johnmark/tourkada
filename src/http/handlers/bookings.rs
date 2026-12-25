use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, Condition};
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::bookings::{Details, OfficeDetails, RideAddresses, Seats, guest_label};
use crate::actions::seats::Taken;
use crate::actions::{self, pickups, seats, waivers};
use crate::http::handlers::customers;
use crate::http::handlers::date_changes::question as question_of;
use crate::http::handlers::guest_emails;
use crate::http::handlers::invoices;
use crate::http::handlers::payments;
use crate::models::{
    AffiliateCode, AuditArea, AuditLog, Booking, BookingSource, CancellationRequest, CancellationRequestStatus,
    Departure, DepartureStatus, DiscountRequest, DiscountRequestStatus, Guest, GuestEmail, GuestEmailStatus,
    MoveRequest, MoveRequestStatus, PortalPolicy, SeatState, User, Waiver,
};
use crate::philippine_time;
use crate::rules::PhoneNumber;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Show {
    #[default]
    All,
    Held,
    Confirmed,
    Expired,
    Cancelled,
    /// Someone waits for an answer about a cancellation or a discount.
    Requests,
}

/// What a Manager chooses for the seats of a new booking or guest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SeatStatus {
    Held,
    Confirmed,
}

impl SeatStatus {
    pub fn seats(self, hold_until: Option<&str>) -> laravel::Result<Seats> {
        Ok(match self {
            Self::Held => Seats::Hold(hold_until.map(philippine_moment).transpose()?),
            Self::Confirmed => Seats::Confirm,
        })
    }
}

/// The moment a date and time field such as "2027-01-05T08:00" means in the Philippines.
pub fn philippine_moment(text: &str) -> laravel::Result<Timestamp> {
    let (day, time) = text.split_once('T').unwrap_or((text, ""));

    philippine_time::moment(day.parse()?, time)
}

/// The day that the page works out the cancellation fees for.
#[laravel::query]
pub struct Asking {
    asked_on: Option<Date>,
}

#[laravel::query]
pub struct BookingFilters {
    #[default]
    show: Show,
    #[default]
    search: String,
}

/// Someone who booked before and books again.
#[laravel::query]
pub struct Returning {
    /// Any guest that they were, because it says who they are.
    pub customer: Option<u64>,
}

impl Returning {
    /// What a new booking starts with, or nothing when their details were deleted.
    pub async fn contact(&self) -> laravel::Result<Option<Value>> {
        let guest = match self.customer {
            Some(id) => Guest::find(id).await?,
            None => None,
        };

        Ok(guest.filter(|guest| guest.last_name.is_some()).map(|guest| {
            json!({
                "id": guest.id,
                "name": guest.name(),
                "first_name": guest.first_name,
                "last_name": guest.last_name,
                "email": guest.email,
                "contact_number": guest.contact_number,
            })
        }))
    }
}

#[laravel::query]
pub struct DepartureFilters {
    from: Option<Date>,
}

#[laravel::input(fills = Booking)]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct BookingForm {
    #[validate(required)]
    source: BookingSource,
    #[validate(max_length(150))]
    emergency_contact_name: Option<String>,
    #[validate(max_length(40), PhoneNumber)]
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
    #[validate(max_length(2000), label = "note")]
    office_note: Option<String>,
}

pub async fn index(Query(filters): Query<BookingFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let mut query = Booking::query().with((
        Booking::guests,
        Booking::agent,
        Booking::departure.with(Departure::tour_package),
    ));

    query = match filters.show {
        Show::All => query,
        Show::Held => query.filter(Booking::in_state(SeatState::Held)),
        Show::Confirmed => query.filter(Booking::in_state(SeatState::Confirmed)),
        Show::Expired => query.filter(Booking::in_state(SeatState::Expired)),
        Show::Requests => query.filter(needs_answer()),
        Show::Cancelled => query.filter(Booking::in_state(SeatState::Cancelled)),
    };

    if !search.is_empty() {
        query = query.filter(matches(search));
    }

    let bookings = query
        .order_by(Booking::id.desc())
        .paginate(25)
        .await?
        .with_query_string()
        .map(|booking| {
            let mut row = summary(&booking);
            row["agent"] = json!(booking.agent.as_ref().map(|agent| &agent.name));

            row
        });

    Ok(inertia::render(
        "bookings/Index",
        props! {
            "bookings" => bookings,
            "show" => filters.show,
            "search" => search,
            "waiting" => Booking::query().filter(needs_answer()).count().await?,
            "failed_emails" => GuestEmail::query().filter(GuestEmail::status.eq(GuestEmailStatus::Failed)).count().await?,
        },
    ))
}

/// A page of departures to book on, with their seats.
pub struct OnSale {
    pub departures: Paginator<Departure>,
    pub seats: HashMap<u64, Taken>,
    pub from: Date,
    pub today: Date,
}

/// Private ones only show up for the office.
pub async fn departures_on_sale(filters: DepartureFilters, for_office: bool) -> laravel::Result<OnSale> {
    let today = philippine_time::today()?;
    let from = filters.from.unwrap_or(today).max(today);
    let now = laravel::now().timestamp();
    let departures = Departure::query()
        .with(Departure::tour_package)
        .filter(Departure::is_private.is_in(if for_office { vec![false, true] } else { vec![false] }))
        // A group has the whole boat, so nobody joins them...
        .filter(Departure::boat_id.is_null())
        .filter(
            Departure::departs_on.ge(from)
                // One that left this morning is gone...
                & db::raw!("(departures.departs_on + departures.departure_time::time) AT TIME ZONE departures.time_zone > {now}")
                & Departure::is_moving.eq(false)
                & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .paginate(25)
        .await?
        .with_query_string();
    let ids: Vec<u64> = departures.items().iter().map(|departure| departure.id).collect();

    Ok(OnSale {
        seats: seats::taken(&ids).await?,
        departures,
        from,
        today,
    })
}

pub async fn create(
    Query(filters): Query<DepartureFilters>,
    Query(returning): Query<Returning>,
) -> laravel::Result<Page> {
    let choices = departures_on_sale(filters, true).await?;

    Ok(inertia::render(
        "bookings/Create",
        props! {
            "seats" => choices.seats,
            "departures" => choices.departures,
            "from" => choices.from,
            "today" => choices.today,
            "customer" => returning.contact().await?,
        },
    ))
}

pub async fn show(mut booking: Booking, Query(asking): Query<Asking>) -> laravel::Result<Page> {
    booking
        .load((
            Booking::guests,
            Booking::agent,
            Booking::payments,
            Booking::affiliate_code.with(AffiliateCode::agent),
            Booking::departure.with(Departure::tour_package),
        ))
        .await?;

    let now = laravel::now().timestamp();
    let today = philippine_time::today()?;
    let departs_on = booking.departure.departs_on;
    let asked_on = asking.asked_on.unwrap_or(today);
    let mut guests: Vec<&Guest> = booking.guests.iter().collect();
    guests.sort_by_key(|guest| (guest.cancelled_at.is_some(), !guest.is_lead, guest.id));

    let guests = guests
        .into_iter()
        .map(|guest| {
            let mut fields = serde_json::to_value(guest)?;
            fields["state"] = serde_json::to_value(guest.state_at(now))?;
            fields["discount_centavos"] = booking.discount_on(guest.price_centavos).into();

            // A no-show counts as cancelling on the day of the trip...
            if guest.no_show_at.is_some() && guest.no_show_override_reason.is_none() {
                fields["no_show_fee_centavos"] = booking.fee_for(guest, departs_on, departs_on)?.into();
            }

            Ok(fields)
        })
        .collect::<laravel::Result<Vec<Value>>>()?;
    let question = actions::date_changes::waiting_for(booking.id).await?;
    let fees = booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .map(|guest| {
            let fee = match question {
                Some(_) => 0,
                None => booking.fee_for(guest, departs_on, asked_on)?,
            };

            Ok((guest.id.to_string(), fee))
        })
        .collect::<laravel::Result<BTreeMap<String, i64>>>()?;
    let history = AuditLog::query()
        .filter(AuditLog::area.eq(AuditArea::Booking) & AuditLog::subject_id.eq(booking.id))
        .order_by(AuditLog::id.desc())
        .get()
        .await?;
    // Their internet addresses are for the audit log, which only an Admin opens...
    let history: Vec<Value> = history
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "actor_name": entry.actor_name,
                "action": entry.action,
                "before": entry.before,
                "after": entry.after,
                "created_at": entry.created_at,
            })
        })
        .collect();
    let waivers: Vec<Value> = Waiver::query()
        .filter(Waiver::booking_id.eq(booking.id))
        .order_by(Waiver::id.asc())
        .get()
        .await?
        .iter()
        .map(|waiver| {
            let guest = booking.guests.iter().find(|guest| guest.id == waiver.guest_id);

            json!({
                "id": waiver.id,
                "guest": guest.and_then(Guest::name),
                "signed_by": waiver.signed_by,
                "signed_at": waiver.signed_at,
                "body": waiver.body,
            })
        })
        .collect();
    let cutoff = booking.departure.booking_cutoff()?;
    let mut details = json!(booking.without_relations());
    details["old_reference"] = json!(booking.old_reference);
    details["emergency_contact_name"] = json!(booking.emergency_contact_name.as_deref());
    details["emergency_contact_number"] = json!(booking.emergency_contact_number.as_deref());
    details["guest_request"] = json!(booking.guest_request.as_deref());
    details["office_note"] = json!(booking.office_note.as_deref());

    let customer = match booking.guests.iter().find(|guest| guest.is_lead) {
        Some(lead) => Some(json!({
            "id": lead.id,
            "other_bookings": Booking::query()
                .filter(customers::made_by(lead.id) & Booking::id.ne(booking.id))
                .count()
                .await?,
        })),
        None => None,
    };

    Ok(inertia::render(
        "bookings/Show",
        props! {
            "customer" => customer,
            "pickup" => pickups::of(&booking, &booking.departure)?,
            "pickups" => pickups::offered(&booking.departure)?,
            "ride" => pickups::ride_of(&booking, &booking.departure),
            "guests" => guests,
            "state" => booking.state(),
            "seats" => seats::taken_on(&booking.departure).await?,
            "is_open" => booking.departure.takes_bookings()?,
            "can_hold" => cutoff > now,
            "cutoff" => cutoff,
            "history" => history,
            "emails" => guest_emails::of_booking(booking.id).await?,
            "payments" => payments::of_booking(&booking).await?,
            "invoice" => invoices::of_booking(&booking).await?,
            "receipt_url" => actions::invoices::receipt_link(&booking).await?,
            "waivers" => waivers,
            "waiver_url" => waivers::link(&booking).await?,
            "recipient" => actions::guest_emails::recipient(&booking).map(str::to_owned),
            "today" => today,
            "booked_on" => philippine_time::day_of(booking.created_at)?,
            "fees" => fees,
            "code" => booking.affiliate_code.as_ref().map(|code| {
                json!({ "id": code.id, "code": code.code, "agent": code.agent.as_ref().map(|agent| &agent.name) })
            }),
            "requests" => discount_requests(&booking).await?,
            "cancellation_requests" => cancellation_requests(&booking, departs_on).await?,
            "move_requests" => move_requests(&booking).await?,
            "agent" => booking.agent.as_ref().map(|agent| &agent.name),
            "question" => question.as_ref().map(question_of),
            "booking" => details,
            "departure" => &*booking.departure,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<BookingForm>,
) -> laravel::Result<Redirect> {
    actions::bookings::change_details(
        Some(&actor),
        booking.id,
        Details {
            emergency_contact_name: form.emergency_contact_name,
            emergency_contact_number: form.emergency_contact_number,
            guest_request: form.guest_request,
            pickup_place: form.pickup_place,
            ride: booking
                .departure()
                .first_or_fail()
                .await?
                .is_ride()
                .then_some(RideAddresses {
                    pickup_address: form.pickup_address,
                    dropoff_address: form.dropoff_address,
                    flight_number: form.flight_number,
                }),
            office: Some(OfficeDetails {
                source: form.source,
                note: form.office_note,
            }),
        },
    )
    .await?;

    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(show, &booking))
}

/// What a list shows about a booking.
pub fn summary(booking: &Booking) -> Value {
    let lead = booking.guests.iter().find(|guest| guest.is_lead);
    let staying = booking.guests.iter().filter(|guest| guest.cancelled_at.is_none());

    json!({
        "id": booking.id,
        "reference": booking.reference,
        "state": booking.state(),
        "lead_guest": lead.and_then(Guest::name),
        "guests": staying.count(),
        "package": booking.departure.tour_package.title,
        "departs_on": booking.departure.departs_on,
        "departure_time": booking.departure.departure_time,
        "time_zone": booking.departure.time_zone,
    })
}

/// Someone waits for an answer about a cancellation, a move or a discount.
pub fn needs_answer() -> Condition {
    Booking::with_guests_left()
        & (Booking::cancellation_requests
            .exists_where(CancellationRequest::status.eq(CancellationRequestStatus::Pending))
            | Booking::move_requests.exists_where(MoveRequest::status.eq(MoveRequestStatus::Pending))
            | Booking::discount_requests.exists_where(DiscountRequest::status.eq(DiscountRequestStatus::Pending)))
}

/// What the customer asked for on the booking site, newest first, with the total on the new date.
async fn move_requests(booking: &Booking) -> laravel::Result<Vec<Value>> {
    let requests = MoveRequest::query()
        .with(MoveRequest::departure)
        .filter(MoveRequest::booking_id.eq(booking.id))
        .order_by(MoveRequest::id.desc())
        .get()
        .await?;

    Ok(requests
        .iter()
        .map(|request| {
            json!({
                "id": request.id,
                "departs_on": request.departure.departs_on,
                "departure_time": request.departure.departure_time,
                "time_zone": request.departure.time_zone,
                "total_centavos": actions::move_requests::total_with(booking, &request.rates),
                "asked_on": request.asked_on,
                "note": request.note,
                "status": request.status,
                "refusal_reason": request.refusal_reason,
            })
        })
        .collect())
}

/// Requests to cancel, newest first, with what each costs or would cost.
pub async fn cancellation_requests(booking: &Booking, departs_on: Date) -> laravel::Result<Vec<Value>> {
    let is_free = actions::date_changes::waiting_for(booking.id).await?.is_some();
    let requests = CancellationRequest::query()
        .with(CancellationRequest::requester)
        .filter(CancellationRequest::booking_id.eq(booking.id))
        .order_by(CancellationRequest::id.desc())
        .get()
        .await?;

    requests
        .iter()
        .map(|request| {
            let leaving = request.leaving(&booking.guests);
            let fee = leaving
                .iter()
                .filter(|_| !is_free)
                .map(|guest| booking.fee_for(guest, departs_on, request.asked_on))
                .sum::<laravel::Result<i64>>()?;

            Ok(json!({
                "id": request.id,
                "requester": request.requester.as_ref().map(|requester| &requester.name),
                "is_everyone": request.guest_ids.is_none(),
                "guests": leaving.iter().map(|guest| guest_label(guest)).collect::<Vec<_>>(),
                "fee_centavos": fee,
                "asked_on": request.asked_on,
                "reason": request.reason,
                "status": request.status,
                "dismissal_reason": request.dismissal_reason,
            }))
        })
        .collect()
}

/// What agents asked for on this booking, newest first.
pub async fn discount_requests(booking: &Booking) -> laravel::Result<Vec<Value>> {
    let requests = DiscountRequest::query()
        .with(DiscountRequest::agent)
        .filter(DiscountRequest::booking_id.eq(booking.id))
        .order_by(DiscountRequest::id.desc())
        .get()
        .await?;

    Ok(requests
        .iter()
        .map(|request| {
            json!({
                "id": request.id,
                "agent": request.agent.name,
                "discount": request.discount,
                "reason": request.reason,
                "status": request.status,
                "refusal_reason": request.refusal_reason,
                "created_at": request.created_at,
            })
        })
        .collect())
}

/// Bookings whose reference, or one of whose guests' name, email or phone number, contains the text.
pub fn matches(search: &str) -> db::Condition {
    let reference: String = search.chars().filter(char::is_ascii_alphanumeric).collect();
    let found = Booking::guests.exists_where(is_guest(search)) | Booking::old_reference.eq(search);

    // A shorter word is more likely to be a name...
    if reference.len() >= 4 {
        found | Booking::reference.contains(&reference)
    } else {
        found
    }
}

/// Guests with this in their name, address or number.
pub fn is_guest(search: &str) -> db::Condition {
    // People write one number as 0917, 917 or +63 917, so compare the digits after the zero...
    let digits: String = search.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_start_matches('0');
    let mut guest = db::Condition::from(db::raw!(
        "(strpos(lower(concat_ws(' ', guests.first_name, guests.last_name)), lower({search})) > 0
          OR strpos(lower(coalesce(guests.email, '')), lower({search})) > 0)"
    ));

    if digits.len() >= 5 {
        guest |= db::Condition::from(db::raw!(
            "(strpos(regexp_replace(coalesce(guests.contact_number, ''), '[^0-9]', '', 'g'), {digits}) > 0
              OR strpos(regexp_replace(coalesce(guests.whatsapp_number, ''), '[^0-9]', '', 'g'), {digits}) > 0)"
        ));
    }

    guest
}
