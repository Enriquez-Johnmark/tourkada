use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::audit::{self, Auditable};
use crate::actions::{
    atomically, boats, cancellation_requests, date_changes, departures, discounts, extras, guest_emails, move_requests,
    office_alerts, pickups, seats, waiting_list,
};
use crate::models::{
    AuditAction, Booking, BookingSource, Departure, DepartureStatus, DownpaymentType, EXTRA_ON_BOAT, Extra, ExtraPer,
    Guest, IN_BOAT_PRICE, Rate, Role, SeatState, User,
};
use crate::philippine_time;
use crate::tenancy;

/// How long an unconfirmed booking keeps its seats, unless the Manager sets another deadline.
const HOLD_HOURS: i64 = 24;

pub const NO_RATE: &str = "This price no longer exists. Reload the page and choose again.";

/// What happens to seats that are taken now.
#[derive(Clone, Copy, Debug)]
pub enum Seats {
    Confirm,
    /// Hold them until this moment, or for the usual time.
    Hold(Option<Timestamp>),
}

pub struct NewBooking {
    pub source: BookingSource,
    pub agent_id: Option<u64>,
    /// The code the customer gave, if any.
    pub affiliate_code: Option<String>,
    /// The rate of each guest, starting with the lead guest.
    pub rate_names: Vec<Option<String>>,
    /// What each guest pays when they agreed on another price before, in the same order. It can be shorter.
    pub prices: Vec<Option<i64>>,
    /// The names of the extras of each guest, in the same order. It can be shorter.
    pub extras: Vec<Vec<String>>,
    pub first_name: Option<String>,
    pub last_name: String,
    /// A guest that the lead guest was on an earlier booking, whose other details they still have.
    pub customer_id: Option<u64>,
    pub email: Option<String>,
    pub contact_number: Option<String>,
    pub seats: Seats,
    pub over_capacity_reason: Option<String>,
}

pub struct NewGuest {
    pub rate_name: Option<String>,
    pub extras: Vec<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub seats: Seats,
    pub over_capacity_reason: Option<String>,
}

pub async fn create(actor: Option<&User>, departure_id: u64, new: NewBooking) -> laravel::Result<Booking> {
    atomically(async || {
        let departure = departures::lock(departure_id).await?;
        refuse_closed(&departure)?;

        if departure.boat_id.is_some() && boats::booking_of(departure.id).await?.is_some() {
            invalid!(status => "A group booked this boat for itself, so nobody else can join the trip.");
        }

        let package = &departure.tour_package;
        let rates = departure.rates();
        let mut chosen = Vec::new();

        for (index, name) in new.rate_names.iter().enumerate() {
            let Some(rate) = departure
                .boat_rate(index)
                .or_else(|| find_rate(&rates, name.as_deref()).cloned())
            else {
                invalid!(seats => NO_RATE);
            };

            chosen.push(rate);
        }

        let code = match &new.affiliate_code {
            Some(code) => Some(discounts::find_code(code, actor).await?),
            None => None,
        };
        let code_discount = match &code {
            Some(code) => {
                discounts::lock_limited(code).await?;
                discounts::of_code(code).await?
            }
            None => None,
        };
        let timing = Timing::of(new.seats, &departure)?;
        let reason = seats::reserve(&departure, chosen.len(), new.over_capacity_reason.as_deref()).await?;
        let company = tenancy::company().await?;

        let booking = create!(Booking {
            departure_id: departure.id,
            reference: free_reference().await?,
            source: new.source,
            rates: rates.clone(),
            booking_terms: company.booking_terms,
            cancellation_policy: company.cancellation_policy,
            cancellation_fees: package.cancellation_fees.clone().unwrap_or(company.cancellation_fees),
            non_refundable_centavos: package.non_refundable_centavos,
            downpayment_percent: match package.downpayment_type {
                DownpaymentType::Full => Some(100),
                DownpaymentType::Percent | DownpaymentType::Fixed => package.downpayment_percent,
            },
            downpayment_centavos: package.downpayment_centavos,
            balance_due_days: company.balance_due_days,
            over_capacity_reason: reason,
            created_by: actor.map(|actor| actor.id),
            agent_id: new.agent_id,
            affiliate_code_id: code.as_ref().map(|code| code.id),
            code_discount: code_discount,
        })
        .await?;

        let mut total = 0;

        for (index, rate) in chosen.iter().enumerate() {
            let names = new.extras.get(index).map(Vec::as_slice).unwrap_or_default();
            let guest = create!(Guest {
                booking_id: booking.id,
                rate_name: rate.name.clone(),
                price_centavos: new.prices.get(index).copied().flatten().unwrap_or(rate.price_centavos),
                extras: extras::choose(package, names, index == 0, &[])?,
                held_until: timing.held_until,
                confirmed_at: timing.confirmed_at,
            })
            .await?;
            total += booking.price_of(&guest);

            if index == 0 {
                let known = match new.customer_id {
                    Some(id) => Guest::find(id).await?,
                    None => None,
                };
                let mut lead = guest;

                // The office can type someone else over the name...
                if let Some(known) = known.filter(|known| known.last_name.as_ref() == Some(&new.last_name)) {
                    update!(lead {
                        birthday: known.birthday,
                        address: known.address,
                        nationality: known.nationality,
                        whatsapp_number: known.whatsapp_number,
                    })
                    .await?;
                }

                update!(lead {
                    is_lead: true,
                    first_name: new.first_name.clone(),
                    last_name: new.last_name.clone(),
                    email: new.email.clone(),
                    contact_number: new.contact_number.clone(),
                })
                .await?;
            }
        }

        audit::changed(
            actor,
            AuditAction::BookingCreated,
            &booking,
            None,
            json!({
                "departure": departure.audit_label(),
                "source": new.source,
                "lead_guest": full_name(new.first_name.as_deref(), Some(&new.last_name)),
                "guests": chosen.len(),
                "affiliate_code": code.as_ref().map(|code| &code.code),
                "discount": booking.code_discount,
                "total_centavos": total,
                "status": timing.state(),
                "held_until": timing.held_until,
                "over_capacity_reason": reason,
            }),
        )
        .await?;

        if let Some(email) = &new.email {
            waiting_list::booked(departure.id, email).await?;
        }

        Ok(booking)
    })
    .await
}

/// Where a ride picks its guests up and drops them off, and the flight they come with.
#[derive(Default)]
pub struct RideAddresses {
    pub pickup_address: Option<String>,
    pub dropoff_address: Option<String>,
    pub flight_number: Option<String>,
}

/// Details of the whole booking that can change later.
pub struct Details {
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_number: Option<String>,
    pub guest_request: Option<String>,
    pub pickup_place: Option<String>,
    /// For a ride. Nothing keeps them as they are.
    pub ride: Option<RideAddresses>,
    /// What only the office changes. Nothing keeps it as it is.
    pub office: Option<OfficeDetails>,
}

pub struct OfficeDetails {
    pub source: BookingSource,
    pub note: Option<String>,
}

pub async fn change_details(actor: Option<&User>, id: u64, details: Details) -> laravel::Result<()> {
    atomically(async || {
        let (departure, before) = lock(id).await?;
        pickups::refuse_unknown(
            &departure.tour_package,
            details.pickup_place.as_deref(),
            before.pickup_place.as_deref(),
        )?;
        let mut after = before.clone();
        update!(after {
            emergency_contact_name: details.emergency_contact_name,
            emergency_contact_number: details.emergency_contact_number,
            guest_request: details.guest_request,
            pickup_place: details.pickup_place,
            // Someone typed new details, so there is something to delete again...
            guest_details_deleted_at: None::<Timestamp>,
        })
        .await?;

        if let Some(ride) = details.ride {
            update!(after {
                pickup_address: ride.pickup_address,
                dropoff_address: ride.dropoff_address,
                flight_number: ride.flight_number,
            })
            .await?;
        }

        if let Some(office) = details.office {
            update!(after {
                source: office.source,
                office_note: office.note
            })
            .await?;
        }

        let (mut old, mut new) = (json!({}), json!({}));

        if before.source != after.source {
            old["source"] = json!(before.source);
            new["source"] = json!(after.source);
        }

        let has_new_pickup = before.pickup_place != after.pickup_place;

        if has_new_pickup {
            old["pickup_place"] = json!(before.pickup_place);
            new["pickup_place"] = json!(after.pickup_place);
        }

        let contact = |booking: &Booking| {
            (
                booking.emergency_contact_name.clone(),
                booking.emergency_contact_number.clone(),
            )
        };
        let has_new_request = before.guest_request != after.guest_request;
        let has_new_ride = ride_of(&before) != ride_of(&after);
        let changed: Vec<&str> = [
            ("emergency_contact", contact(&before) != contact(&after)),
            ("guest_request", has_new_request),
            ("ride_details", has_new_ride),
            ("office_note", before.office_note != after.office_note),
        ]
        .into_iter()
        .filter_map(|(name, is_changed)| is_changed.then_some(name))
        .collect();

        if !changed.is_empty() {
            new["details_changed"] = json!(changed);
        }

        if new == json!({}) {
            return Ok(());
        }

        audit::changed(actor, AuditAction::BookingUpdated, &after, Some(old), new).await?;

        // The office reads a booking when it arrives, so a request that comes later needs to be pointed out...
        if (has_new_request || has_new_pickup || has_new_ride) && actor.is_none_or(|actor| actor.role == Role::Agent) {
            let (what, message) = if has_new_ride {
                (
                    "ride",
                    "The guests changed where to pick them up or drop them off, or their flight. Tell the driver.",
                )
            } else if has_new_request {
                ("request", "Read what the guests want you to know about their trip.")
            } else {
                (
                    "pick-up",
                    "The guests want to wait somewhere else. Check the pick-up list of the trip.",
                )
            };
            office_alerts::send(
                &before,
                &departure,
                &format!("A {what} changed on booking {}", before.reference),
                message,
            )
            .await?;
        }

        Ok(())
    })
    .await
}

/// What a guest told us about their ride, to see whether it changed.
fn ride_of(booking: &Booking) -> [Option<&String>; 3] {
    [
        &booking.pickup_address,
        &booking.dropoff_address,
        &booking.flight_number,
    ]
    .map(|field| field.as_deref())
}

/// Secure the seats of everyone who is waiting. Guests whose hold ran out need seats that are still free.
pub async fn confirm(actor: &User, id: u64, over_capacity_reason: Option<&str>) -> laravel::Result<()> {
    atomically(async || {
        let (departure, booking) = lock(id).await?;
        refuse_closed(&departure)?;

        let waiting = waiting_guests(&booking)?;
        let reason = seats::reserve(&departure, expired(&waiting), over_capacity_reason).await?;
        let now = laravel::now().timestamp();

        for mut guest in waiting.iter().cloned() {
            update!(guest { confirmed_at: now }).await?;
        }

        record_seats(
            Some(actor),
            AuditAction::BookingConfirmed,
            booking,
            json!({ "status": SeatState::Confirmed, "guests_confirmed": waiting.len() }),
            reason,
        )
        .await
    })
    .await
}

/// Secure the seats of a booking that was paid for. Answers `false` when its hold ran out and others have the seats, or
/// when the departure takes no guests any more. Lock the departure and the booking first.
pub async fn confirm_paid(actor: Option<&User>, booking: &Booking, departure: &Departure) -> laravel::Result<bool> {
    let waiting = waiting_guests(booking)?;
    let left = i64::from(departure.capacity) - seats::taken_on(departure).await?.total();

    if refuse_closed(departure).is_err()
        || i64::try_from(expired(&waiting))? > left.max(0)
        || !boats::is_still_theirs(departure).await?
    {
        return Ok(false);
    }

    let now = laravel::now().timestamp();

    for mut guest in waiting.iter().cloned() {
        update!(guest { confirmed_at: now }).await?;
    }

    record_seats(
        actor,
        AuditAction::BookingConfirmed,
        booking.clone(),
        json!({ "status": SeatState::Confirmed, "guests_confirmed": waiting.len() }),
        None,
    )
    .await?;

    Ok(true)
}

/// Hold the seats of everyone who is waiting until another moment.
pub async fn hold(
    actor: &User,
    id: u64,
    until: Option<Timestamp>,
    over_capacity_reason: Option<&str>,
) -> laravel::Result<()> {
    atomically(async || {
        let (departure, booking) = lock(id).await?;
        refuse_closed(&departure)?;

        let waiting = waiting_guests(&booking)?;
        let reason = seats::reserve(&departure, expired(&waiting), over_capacity_reason).await?;
        let timing = Timing::of(Seats::Hold(until), &departure)?;

        for mut guest in waiting {
            update!(guest {
                held_until: timing.held_until
            })
            .await?;
        }

        record_seats(
            Some(actor),
            AuditAction::BookingHeld,
            booking,
            json!({ "held_until": timing.held_until }),
            reason,
        )
        .await
    })
    .await
}

pub async fn add_guest(actor: Option<&User>, id: u64, new: NewGuest) -> laravel::Result<Guest> {
    atomically(async || {
        let (departure, booking) = lock(id).await?;
        refuse_closed(&departure)?;

        if booking.state() == SeatState::Cancelled {
            invalid!(status => "This booking is cancelled. Create a new one instead.");
        }

        let coming = booking
            .guests
            .iter()
            .filter(|guest| guest.cancelled_at.is_none())
            .count();
        let Some(rate) = departure
            .boat_rate(coming)
            .or_else(|| find_rate(&booking.rates, new.rate_name.as_deref()).cloned())
        else {
            invalid!(rate_name => NO_RATE);
        };
        let timing = Timing::of(new.seats, &departure)?;
        let reason = seats::reserve(&departure, 1, new.over_capacity_reason.as_deref()).await?;
        let guest = create!(Guest {
            booking_id: booking.id,
            first_name: new.first_name,
            last_name: new.last_name,
            rate_name: rate.name.clone(),
            price_centavos: rate.price_centavos,
            extras: extras::choose(&departure.tour_package, &new.extras, false, &[])?,
            held_until: timing.held_until,
            confirmed_at: timing.confirmed_at,
        })
        .await?;

        record_seats(
            actor,
            AuditAction::GuestAdded,
            booking,
            json!({
                "guest": guest.name(),
                "rate": guest.rate_name,
                "price_centavos": guest.price_centavos,
                "extras": guest.extras,
                "status": timing.state(),
                "held_until": timing.held_until,
            }),
            reason,
        )
        .await?;

        Ok(guest)
    })
    .await
}

/// Cancel these guests, or everyone left on the booking. Their seats are free at once, and the fee counts from the day
/// they asked.
pub async fn cancel(
    actor: Option<&User>,
    id: u64,
    guest_ids: Option<&[u64]>,
    asked_on: Date,
    reason: &str,
) -> laravel::Result<()> {
    atomically(async || {
        let (departure, mut booking) = lock(id).await?;

        if asked_on > philippine_time::today()? {
            invalid!(asked_on => "This day hasn't come yet.");
        }

        if asked_on < philippine_time::day_of(booking.created_at)? {
            invalid!(asked_on => "This is before the booking was made.");
        }

        if departure.status.is_final() {
            invalid!(status => format!(
                "The departure is {}, so its bookings can't be cancelled.",
                departure.status.word()
            ));
        }

        if departure.boat_id.is_some()
            && let Some(ids) = guest_ids
        {
            give_up_extra_places(&mut booking, ids).await?;
        }

        let left: Vec<&Guest> = booking
            .guests
            .iter()
            .filter(|guest| guest.cancelled_at.is_none())
            .collect();
        let leaving: Vec<&Guest> = left
            .iter()
            .copied()
            .filter(|guest| guest_ids.is_none_or(|ids| ids.contains(&guest.id)))
            .collect();

        if leaving.is_empty() {
            invalid!(status => "This is already cancelled.");
        }

        if leaving.len() < left.len() && leaving.iter().any(|guest| guest.is_lead) {
            invalid!(status => "Choose another lead guest first, or cancel the whole booking.");
        }

        // While the company asks for another date, leaving costs nothing...
        let is_free = date_changes::waiting_for(booking.id).await?.is_some();
        let mut owed = Vec::new();

        for guest in leaving {
            let fee = if is_free {
                0
            } else {
                booking.fee_for(guest, departure.departs_on, asked_on)?
            };
            owed.push((guest, fee));
        }

        release(actor, &booking, &owed, asked_on, reason).await?;
        date_changes::settle(actor, booking.id).await?;
        let cancelled: Vec<u64> = owed.iter().map(|(guest, _)| guest.id).collect();

        guest_emails::cancelled(actor, booking.id, &cancelled).await
    })
    .await
}

/// Whoever leaves a group on a boat gives up a place that costs extra, while there is one (D-139). So the price that
/// goes is the same, whoever it is.
async fn give_up_extra_places(booking: &mut Booking, leaving: &[u64]) -> laravel::Result<()> {
    let pays = |guest: &Guest, rate: &str| guest.cancelled_at.is_none() && guest.rate_name.as_deref() == Some(rate);

    for id in leaving {
        let guests = &booking.guests;
        let included = guests
            .iter()
            .position(|guest| guest.id == *id && pays(guest, IN_BOAT_PRICE));
        let extra = guests
            .iter()
            .position(|guest| !leaving.contains(&guest.id) && pays(guest, EXTRA_ON_BOAT));

        if let (Some(included), Some(extra)) = (included, extra) {
            let (mut leaves, mut stays) = (guests[included].clone(), guests[extra].clone());
            swap_prices(&mut leaves, &mut stays).await?;
            booking.load(Booking::guests).await?;
        }
    }

    Ok(())
}

async fn swap_prices(one: &mut Guest, other: &mut Guest) -> laravel::Result<()> {
    let (name, price) = (one.rate_name.clone(), one.price_centavos);
    update!(one {
        rate_name: other.rate_name.clone(),
        price_centavos: other.price_centavos,
    })
    .await?;
    update!(other {
        rate_name: name,
        price_centavos: price,
    })
    .await
}

/// Cancel everyone left because the company called their trip off, so nobody owes a fee. Lock the departure and the
/// booking first.
pub async fn cancel_free(actor: Option<&User>, booking: &Booking, reason: &str) -> laravel::Result<()> {
    let owed: Vec<(&Guest, i64)> = booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .map(|guest| (guest, 0))
        .collect();

    release(actor, booking, &owed, philippine_time::today()?, reason).await
}

/// Free the seats of these guests, with what each of them owes.
async fn release(
    actor: Option<&User>,
    booking: &Booking,
    owed: &[(&Guest, i64)],
    asked_on: Date,
    reason: &str,
) -> laravel::Result<()> {
    let left = booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none())
        .count();
    let action = if owed.len() == left {
        AuditAction::BookingCancelled
    } else {
        AuditAction::GuestCancelled
    };
    let names: Vec<String> = owed.iter().map(|(guest, _)| guest_label(guest)).collect();
    let total: i64 = owed.iter().map(|(_, fee)| fee).sum();
    let now = laravel::now().timestamp();

    for (guest, fee) in owed {
        let mut guest = Guest::clone(guest);
        update!(guest {
            cancelled_at: now,
            cancellation_reason: reason,
            cancellation_asked_on: asked_on,
            cancellation_fee_centavos: *fee,
        })
        .await?;
    }

    audit::changed(
        actor,
        action,
        booking,
        None,
        json!({
            "guests": names,
            "asked_on": asked_on,
            "cancellation_fee_centavos": total,
            "cancellation_reason": reason,
        }),
    )
    .await?;

    if owed.len() == left {
        move_requests::drop_pending(booking.id).await?;
    }

    cancellation_requests::settle(actor, booking.id).await
}

/// The booking's emails go to its lead guest, so that person needs a name and a way to be reached.
pub async fn choose_lead(actor: &User, id: u64, guest_id: u64) -> laravel::Result<()> {
    atomically(async || {
        let (departure, booking) = lock(id).await?;
        let mut next = booking
            .guests
            .iter()
            .find(|guest| guest.id == guest_id && guest.cancelled_at.is_none())
            .cloned()
            .or_abort(404)?;

        if next.is_lead {
            return Ok(());
        }

        if next.last_name.is_none() || (next.email.is_none() && next.contact_number.is_none()) {
            invalid!(status => "Add this guest's name and an email address or contact number first.");
        }

        let before = booking.guests.iter().find(|guest| guest.is_lead).cloned();
        let before_name = before.as_ref().and_then(Guest::name);

        let mut extras = next.extras.to_vec();

        // What is for the whole booking goes with the lead guest...
        if let Some(mut lead) = before {
            let (shared, own): (Vec<Extra>, Vec<Extra>) = lead
                .extras
                .iter()
                .cloned()
                .partition(|extra| extra.per == ExtraPer::Booking);
            extras.extend(shared);
            update!(lead {
                is_lead: false,
                extras: own
            })
            .await?;

            // ...and so does the price of the boat.
            if departure.boat_id.is_some() {
                swap_prices(&mut lead, &mut next).await?;
            }
        }

        update!(next {
            is_lead: true,
            extras: extras
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::LeadGuestChanged,
            &booking,
            Some(json!({ "lead_guest": before_name })),
            json!({ "lead_guest": next.name() }),
        )
        .await
    })
    .await
}

/// Lock a departure and then one of its bookings, always in that order, so two changes never wait for each other.
pub async fn lock(id: u64) -> laravel::Result<(Departure, Booking)> {
    let departure_id = Booking::find(id).await?.or_abort(404)?.departure_id;
    let departure = departures::lock(departure_id).await?;

    Ok((departure, lock_on(id, departure_id).await?))
}

/// Lock a booking of a departure that is already locked. It has moved meanwhile if it isn't there.
pub async fn lock_on(id: u64, departure_id: u64) -> laravel::Result<Booking> {
    Booking::query()
        .with((Booking::guests, Booking::agent))
        .filter(Booking::id.eq(id) & Booking::departure_id.eq(departure_id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(409)
}

pub fn guest_label(guest: &Guest) -> String {
    guest.name().unwrap_or_else(|| "A guest without a name yet".to_owned())
}

/// When seats taken now are held or confirmed.
struct Timing {
    held_until: Option<Timestamp>,
    confirmed_at: Option<Timestamp>,
}

impl Timing {
    fn of(seats: Seats, departure: &Departure) -> laravel::Result<Self> {
        let now = laravel::now().timestamp();
        let Seats::Hold(until) = seats else {
            return Ok(Self {
                held_until: None,
                confirmed_at: Some(now),
            });
        };
        let cutoff = departure.booking_cutoff()?;

        if cutoff <= now {
            invalid!(hold_until => "The booking cutoff has passed, so seats can't be held. Confirm the booking instead.");
        }

        let until = until.unwrap_or(now + HOLD_HOURS.hours());

        if until <= now {
            invalid!(hold_until => "Choose a time that hasn't passed in the Philippines.");
        }

        Ok(Self {
            held_until: Some(until.min(cutoff)),
            confirmed_at: None,
        })
    }

    fn state(&self) -> SeatState {
        if self.confirmed_at.is_some() {
            SeatState::Confirmed
        } else {
            SeatState::Held
        }
    }
}

fn refuse_closed(departure: &Departure) -> laravel::Result<()> {
    if !matches!(
        departure.status,
        DepartureStatus::Scheduled | DepartureStatus::Confirmed
    ) {
        invalid!(status => format!("This departure is {}, so it takes no bookings.", departure.status.word()));
    }

    if departure.has_left()? {
        invalid!(status => "This trip has already left.");
    }

    if departure.is_moving {
        invalid!(status => "The guests of this departure were asked to move, so its seats can't change now.");
    }

    Ok(())
}

pub fn find_rate<'a>(rates: &'a [Rate], name: Option<&str>) -> Option<&'a Rate> {
    rates.iter().find(|rate| rate.name.as_deref() == name)
}

/// Everyone who isn't confirmed or cancelled.
fn waiting_guests(booking: &Booking) -> laravel::Result<Vec<Guest>> {
    let waiting: Vec<Guest> = booking
        .guests
        .iter()
        .filter(|guest| guest.cancelled_at.is_none() && guest.confirmed_at.is_none())
        .cloned()
        .collect();

    if waiting.is_empty() {
        invalid!(status => match booking.state() {
            SeatState::Cancelled => "This booking is cancelled.",
            _ => "Everyone on this booking is already confirmed.",
        });
    }

    Ok(waiting)
}

fn expired(guests: &[Guest]) -> usize {
    let now = laravel::now().timestamp();

    guests
        .iter()
        .filter(|guest| guest.state_at(now) == SeatState::Expired)
        .count()
}

/// Record a change to a booking's seats, and why it went over the capacity if it did.
async fn record_seats(
    actor: Option<&User>,
    action: AuditAction,
    mut booking: Booking,
    mut after: Value,
    over_capacity_reason: Option<&str>,
) -> laravel::Result<()> {
    if let Some(reason) = over_capacity_reason {
        update!(booking {
            over_capacity_reason: reason
        })
        .await?;
        after["over_capacity_reason"] = reason.into();
    }

    audit::changed(actor, action, &booking, None, after).await
}

/// References are random, so one that is already taken is rare, but the company's bookings must never share one.
async fn free_reference() -> laravel::Result<String> {
    loop {
        let reference = Booking::new_reference();

        if !Booking::query()
            .filter(Booking::reference.eq(&reference))
            .exists()
            .await?
        {
            return Ok(reference);
        }
    }
}

fn full_name(first: Option<&str>, last: Option<&str>) -> String {
    [first, last].into_iter().flatten().collect::<Vec<_>>().join(" ")
}
