use std::collections::BTreeSet;

use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit::{self, Auditable};
use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::{atomically, bookings, date_changes, departures, packages, rides, seats};
use crate::mail::long_day;
use crate::models::{
    AuditAction, BlackoutDate, BoatClosure, BoatTrip, Booking, Company, Departure, DepartureStatus, GuestEmailKind,
    LONGEST_TRIP_DAYS, PackageStatus, Payment, PaymentStatus, TourPackage, User, Vehicle,
};
use crate::{philippine_time, readable_code, tenancy, time_zones};

/// How far ahead guests can book a boat or a van.
pub const BOOKABLE_DAYS: i64 = 365;

/// How long an empty trip stays after its hold ran out, for a payment that comes late (BR-18e).
const LATE_PAYMENT_HOURS: i64 = 24;

pub const PRIVATE_CODE_LENGTH: usize = 16;

/// Lock a boat until the surrounding transaction ends. Whoever gives it a trip holds this lock, so it never has two.
///
/// Lock a departure and a package before it, never after it.
pub async fn lock(id: u64) -> laravel::Result<Vehicle> {
    Vehicle::query()
        .filter(Vehicle::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

/// The boats on offer, with their trips that guests can book, in order of price.
pub async fn on_offer() -> laravel::Result<Vec<Vehicle>> {
    let mut boats = Vehicle::query()
        .with((Vehicle::boat_photos, Vehicle::boat_trips.with(BoatTrip::tour_package)))
        .filter(Vehicle::is_offered.eq(true) & Vehicle::retired_at.is_null())
        .order_by(Vehicle::name.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;
    boats.retain(|boat| !trips_on_offer(boat).is_empty());

    Ok(boats)
}

/// The trips that a group can book, with the lowest price first. Needs the trips and their packages.
pub fn trips_on_offer(boat: &Vehicle) -> Vec<&BoatTrip> {
    let mut trips: Vec<&BoatTrip> = boat
        .boat_trips
        .iter()
        .filter(|trip| {
            trip.tour_package.status == PackageStatus::Published && boat.guests_on(&trip.tour_package).is_some()
        })
        .collect();
    trips.sort_by_key(|trip| (trip.price_centavos, trip.id));

    trips
}

/// What keeps a boat busy, and until when.
#[derive(Default)]
pub struct Calendar {
    trips: Vec<Departure>,
    closures: Vec<BoatClosure>,
    blackouts: Vec<BlackoutDate>,
}

impl Calendar {
    /// Everything about this boat from one day to another.
    pub async fn of(boat_id: u64, first: Date, last: Date) -> laravel::Result<Self> {
        Ok(Self {
            trips: trips_of(boat_id, first, last).await?,
            closures: BoatClosure::query()
                .filter(
                    BoatClosure::vehicle_id.eq(boat_id)
                        & BoatClosure::starts_on.le(last)
                        & BoatClosure::ends_on.ge(first),
                )
                .get()
                .await?,
            blackouts: BlackoutDate::query()
                .filter(BlackoutDate::starts_on.le(last) & BlackoutDate::ends_on.ge(first))
                .get()
                .await?,
        })
    }

    /// Everything about this boat for as long as guests can book it.
    pub async fn of_the_year(boat_id: u64) -> laravel::Result<Self> {
        let today = philippine_time::today()?;

        Self::of(boat_id, today, today + (BOOKABLE_DAYS + LONGEST_TRIP_DAYS).days()).await
    }

    /// The days on which the boat can leave for this trip, from today.
    pub fn free_days(&self, package: &TourPackage) -> laravel::Result<Vec<Date>> {
        let today = philippine_time::today()?;
        let mut free = Vec::new();

        for day in (0..=BOOKABLE_DAYS).map(|days| today + days.days()) {
            if self.is_free(day, package.last_day_from(day)) && is_bookable(package, day)? {
                free.push(day);
            }
        }

        Ok(free)
    }

    /// Whether the boat can leave on this day for a trip that ends on `last`.
    fn is_free(&self, day: Date, last: Date) -> bool {
        !self
            .trips
            .iter()
            .any(|trip| trip.departs_on <= last && trip.last_day() >= day)
            && !self
                .closures
                .iter()
                .any(|closure| closure.starts_on <= last && closure.ends_on >= day)
            && !self.blackouts.iter().any(|blackout| blackout.covers(day))
    }
}

/// The trips that keep this boat busy on any of these days.
async fn trips_of(boat_id: u64, first: Date, last: Date) -> laravel::Result<Vec<Departure>> {
    trips_with(&[boat_id], first, last).await
}

/// The trips that keep any of these boats or vans busy on any of these days, with their vehicles. A group's own trip
/// counts only while someone has a seat on it.
pub async fn trips_with(vehicle_ids: &[u64], first: Date, last: Date) -> laravel::Result<Vec<Departure>> {
    let trips = Departure::query()
        .with((Departure::tour_package, Departure::vehicles))
        .has_where(Departure::vehicles, Vehicle::id.is_in(vehicle_ids.iter().copied()))
        .filter(
            // A van can leave for a ride the evening before...
            Departure::departs_on.between(first - LONGEST_TRIP_DAYS.days(), last + 1.day())
                & Departure::status.is_in([
                    DepartureStatus::Draft,
                    DepartureStatus::Scheduled,
                    DepartureStatus::Confirmed,
                ]),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let ids: Vec<u64> = trips.iter().map(|trip| trip.id).collect();
    let taken = seats::taken(&ids).await?;
    let mut busy = Vec::new();

    for trip in trips {
        let (starts_on, ends_on) = trip.busy_days()?;

        if starts_on <= last && ends_on >= first && (trip.boat_id.is_none() || taken.contains_key(&trip.id)) {
            busy.push(trip);
        }
    }

    Ok(busy)
}

/// When a trip on this day can still be booked: it leaves after the booking cutoff, and booking has opened.
fn is_bookable(package: &TourPackage, day: Date) -> laravel::Result<bool> {
    let Some(time) = &package.departure_time else {
        return Ok(false);
    };
    let leaves = time_zones::moment(&package.time_zone, day, time)?;
    let cutoff = leaves - i64::from(package.booking_cutoff_hours).hours();

    Ok(cutoff > laravel::now().timestamp() && package.opens_on(day)?.is_none())
}

/// The days of the coming year on which this boat can leave for this trip.
pub async fn free_days(boat_id: u64, package: &TourPackage) -> laravel::Result<Vec<Date>> {
    Calendar::of_the_year(boat_id).await?.free_days(package)
}

/// The trips of a boat from today, each with how many guests have a seat.
pub async fn upcoming(boat_id: u64) -> laravel::Result<Vec<(Departure, i64)>> {
    let today = philippine_time::today()?;
    let trips = trips_of(boat_id, today, today + (BOOKABLE_DAYS + LONGEST_TRIP_DAYS).days()).await?;
    let ids: Vec<u64> = trips.iter().map(|trip| trip.id).collect();
    let taken = seats::taken(&ids).await?;

    Ok(trips
        .into_iter()
        .map(|trip| {
            let guests = taken.get(&trip.id).map_or(0, |taken| taken.total());

            (trip, guests)
        })
        .collect())
}

/// Whether guests can book a boat of this company now.
pub async fn has_offers(company: &Company) -> laravel::Result<bool> {
    if !company.rents_boats {
        return Ok(false);
    }

    Ok(!on_offer().await?.is_empty())
}

/// Make a trip for one group on this boat, at today's price. The boat is theirs as soon as someone has a seat on it, so
/// book in the same transaction.
pub async fn plan(actor: Option<&User>, boat_id: u64, package_id: u64, day: Date) -> laravel::Result<Departure> {
    atomically(async || {
        let package = packages::lock(package_id).await?;
        let boat = lock(boat_id).await?;
        let trip = BoatTrip::query()
            .filter(BoatTrip::vehicle_id.eq(boat.id) & BoatTrip::tour_package_id.eq(package.id))
            .first()
            .await?;
        let (Some(trip), Some(capacity), Some(time), true) = (
            trip,
            boat.guests_on(&package),
            package.departure_time.clone(),
            tenancy::company().await?.rents_boats
                && boat.is_offered
                && boat.retired_at.is_none()
                && package.status == PackageStatus::Published,
        ) else {
            invalid!(status => "This boat doesn't sail this trip any more. Choose another one.");
        };

        let last = philippine_time::today()? + BOOKABLE_DAYS.days();

        if day > last || !is_bookable(&package, day)? {
            invalid!(day => "Booking for this day isn't open. Choose another one.");
        }

        refuse_busy(&boat, day, package.last_day_from(day), None).await?;

        let mut departure = create!(Departure {
            tour_package_id: package.id,
            status: DepartureStatus::Scheduled,
            departs_on: day,
            departure_time: time,
            min_pax: 1,
            capacity: capacity,
            decision_on: day,
            is_private: true,
            private_code: readable_code::generate(PRIVATE_CODE_LENGTH),
            boat_id: boat.id,
            own_price_centavos: trip.price_centavos,
            included_guests: trip.included_guests,
            extra_guest_centavos: trip.extra_guest_centavos,
        })
        .await?;
        departure.vehicles().attach(&boat).await?;
        departure.load(Departure::tour_package).await?;
        audit::created(actor, AuditAction::DepartureCreated, &departure).await?;

        Ok(departure)
    })
    .await
}

/// Refuse days on which the boat is busy, other than with this departure. Lock the boat first.
async fn refuse_busy(boat: &Vehicle, first: Date, last: Date, own: Option<u64>) -> laravel::Result<()> {
    let mut calendar = Calendar::of(boat.id, first, last).await?;
    calendar.trips.retain(|trip| Some(trip.id) != own);

    if !calendar.is_free(first, last) {
        invalid!(day => format!("{} isn't free then any more. Choose another day.", boat.name));
    }

    Ok(())
}

/// Whether the group of this departure still has its boat to itself. A departure without a boat of its own always has.
///
/// Locks the boat, so the answer stays true until the surrounding transaction ends. Lock the departure first.
pub async fn is_still_theirs(departure: &Departure) -> laravel::Result<bool> {
    let Some(boat_id) = departure.boat_id else {
        return Ok(true);
    };
    let boat = lock(boat_id).await?;
    let (first, last) = departure.busy_days()?;
    let calendar = Calendar::of(boat.id, first, last).await?;
    let (from, until) = departure.busy()?;

    for trip in calendar.trips.iter().filter(|trip| trip.id != departure.id) {
        let (starts, ends) = trip.busy()?;

        if starts < until && from < ends {
            return Ok(false);
        }
    }

    Ok(calendar.closures.is_empty())
}

/// Refuse seats on a whole boat that someone else has now (BR-18d).
pub async fn claim(departure: &Departure) -> laravel::Result<()> {
    if !is_still_theirs(departure).await? {
        invalid!(status => if departure.is_ride() {
            "The hold on this van ran out, and it isn't free at this time any more."
        } else {
            "The hold on this boat ran out, and it isn't free on these days any more."
        });
    }

    Ok(())
}

/// Refuse to give a departure a boat that a group has to itself on the same days (BR-18c). Boats that are on two shared
/// trips are only a warning. Lock the departure first.
pub async fn refuse_booked(departure: &Departure, boat_ids: &BTreeSet<u64>) -> laravel::Result<()> {
    // In the order of their IDs, so two people who do this never wait for each other...
    for id in boat_ids {
        let boat = lock(*id).await?;
        let booked = trips_of(boat.id, departure.departs_on, departure.last_day())
            .await?
            .into_iter()
            .find(|trip| trip.id != departure.id && trip.boat_id == Some(boat.id));

        if let Some(trip) = booked {
            invalid!(vehicle_ids => format!(
                "A group has {} to itself for {} on {}. Choose another {}.",
                boat.name,
                trip.tour_package.title,
                long_day(trip.departs_on),
                if trip.is_ride() { "van" } else { "boat" }
            ));
        }
    }

    Ok(())
}

/// Refuse a package that got longer when a boat then has two trips at once. Lock the package first, and call it with
/// the new days.
pub async fn refuse_longer(package: &TourPackage) -> laravel::Result<()> {
    let ahead = Departure::query()
        .with((Departure::tour_package, Departure::vehicles))
        .filter(
            Departure::tour_package_id.eq(package.id)
                & Departure::departs_on.ge(philippine_time::today()? - LONGEST_TRIP_DAYS.days())
                & Departure::status.is_in([
                    DepartureStatus::Draft,
                    DepartureStatus::Scheduled,
                    DepartureStatus::Confirmed,
                ]),
        )
        .order_by(Departure::departs_on.asc())
        .get()
        .await?;
    let boats: BTreeSet<u64> = ahead
        .iter()
        .flat_map(|departure| departure.vehicles.iter().map(|vehicle| vehicle.id))
        .collect();

    for id in boats {
        let boat = lock(id).await?;

        for departure in ahead
            .iter()
            .filter(|departure| departure.vehicles.iter().any(|vehicle| vehicle.id == id))
        {
            let others = trips_of(id, departure.departs_on, departure.last_day()).await?;
            let has_itself = |trip: &Departure| trip.boat_id == Some(id);
            let is_there = others.iter().any(|trip| trip.id == departure.id);

            if is_there
                && others
                    .iter()
                    .any(|other| other.id != departure.id && (has_itself(other) || has_itself(departure)))
            {
                invalid!(itinerary => format!(
                    "With these days, {} has two trips at once around {}. Move one of them first.",
                    boat.name,
                    long_day(departure.departs_on)
                ));
            }
        }
    }

    Ok(())
}

/// Close a boat for some days, such as for repairs.
pub async fn close(
    actor: &User,
    boat_id: u64,
    starts_on: Date,
    ends_on: Date,
    reason: Option<&str>,
) -> laravel::Result<()> {
    atomically(async || {
        let boat = lock(boat_id).await?;

        if let Some(trip) = trips_of(boat.id, starts_on, ends_on).await?.first() {
            invalid!(starts_on => format!(
                "{} has a trip on {}: {}. Move or cancel it first, or choose other days.",
                boat.name,
                long_day(trip.departs_on),
                trip.tour_package.title
            ));
        }

        create!(BoatClosure {
            vehicle_id: boat.id,
            starts_on: starts_on,
            ends_on: ends_on,
            reason: reason,
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::VehicleClosed,
            &boat,
            None,
            json!({ "starts_on": starts_on, "ends_on": ends_on, "reason": reason }),
        )
        .await
    })
    .await
}

pub async fn reopen(actor: &User, closure: &BoatClosure) -> laravel::Result<()> {
    atomically(async || {
        let boat = lock(closure.vehicle_id).await?;
        let closure = BoatClosure::find(closure.id).await?.or_abort(404)?;
        audit::changed(
            Some(actor),
            AuditAction::VehicleReopened,
            &boat,
            None,
            json!({ "starts_on": closure.starts_on, "ends_on": closure.ends_on }),
        )
        .await?;
        closure.delete().await?;

        Ok(())
    })
    .await
}

/// Move a group to another day on the same boat, at the price they have (D-140). `asked_by_group` means that they
/// wanted it, so a move to a later day doesn't make it cheaper to cancel.
pub async fn move_day(actor: &User, departure_id: u64, day: Date, asked_by_group: bool) -> laravel::Result<()> {
    atomically(async || {
        let before = departures::lock(departure_id).await?;
        let boat_id = before.boat_id.filter(|_| !before.is_ride()).or_abort(404)?;

        if !before.takes_bookings()? {
            invalid!(day => "This trip can't move any more.");
        }

        if day == before.departs_on {
            invalid!(day => "The trip is on this day already.");
        }

        let booking = coming_on(&before).await?;
        let boat = lock(boat_id).await?;

        if departures::blackout_message(day).await?.is_some()
            || before.moment(day, &before.departure_time)? <= laravel::now().timestamp()
        {
            invalid!(day => "Nothing leaves on this day. Choose another one.");
        }

        refuse_busy(&boat, day, before.tour_package.last_day_from(day), Some(before.id)).await?;

        let mut after = before.clone();
        update!(after {
            departs_on: day,
            decision_on: day,
        })
        .await?;

        let email = NewEmail {
            kind: GuestEmailKind::Moved,
            subject: format!("Your trip is now on {}", long_day(day)),
            message: "Your trip has moved, and you still have the same boat. Here are the new details.".to_owned(),
            once_key: None,
        };

        moved(actor, booking, &before, &after, asked_by_group, email).await
    })
    .await
}

/// The booking of a group that can move, locked with its guests. Lock its departure first.
pub async fn coming_on(departure: &Departure) -> laravel::Result<Booking> {
    let what = if departure.is_ride() { "van" } else { "boat" };
    let Some(booking) = booking_of(departure.id).await? else {
        invalid!(day => format!("Nobody has this {what} now. Book it again for the new day."));
    };
    let booking = bookings::lock_on(booking.id, departure.id).await?;

    if date_changes::active_guests(&booking).is_empty() {
        invalid!(day => format!("The hold on this {what} ran out. Hold it again first."));
    }

    Ok(booking)
}

/// Bring the booking of a group along to the new day of its departure, and tell them.
pub async fn moved(
    actor: &User,
    mut booking: Booking,
    before: &Departure,
    after: &Departure,
    asked_by_group: bool,
    email: NewEmail,
) -> laravel::Result<()> {
    let is_held = date_changes::active_guests(&booking)
        .iter()
        .any(|guest| guest.confirmed_at.is_none());

    if is_held && after.booking_cutoff()? <= laravel::now().timestamp() {
        invalid!(day => "Booking for this day has closed. Confirm the booking first.");
    }

    date_changes::hold_usual_time(&booking, after).await?;

    if asked_by_group {
        let days_left = philippine_time::today()?.until(before.departs_on)?.get_days();
        let days_left = booking
            .days_left_when_moved
            .map_or(days_left, |days| days.min(days_left));
        update!(booking {
            days_left_when_moved: days_left
        })
        .await?;
    }

    audit::changed(
        Some(actor),
        AuditAction::BookingMoved,
        &booking,
        Some(json!({ "departure": before.audit_label() })),
        json!({ "departure": after.audit_label() }),
    )
    .await?;
    guest_emails::queue(Some(actor), &booking, email).await?;

    Ok(())
}

/// Make a trip like this one on another day, for the group of a trip that was cancelled. It keeps its price.
pub async fn again_on(from: &Departure, day: Date) -> laravel::Result<Departure> {
    if from.is_ride() {
        return rides::again_on(from, day).await;
    }

    let boat = lock(from.boat_id.or_abort(404)?).await?;

    if boat.retired_at.is_some() || !is_bookable(&from.tour_package, day)? {
        invalid!(day => "This day is no longer available. Choose another one.");
    }

    refuse_busy(&boat, day, from.tour_package.last_day_from(day), None).await?;

    let mut departure = create!(Departure {
        status: DepartureStatus::Scheduled,
        departs_on: day,
        decision_on: day,
        cancellation_reason: None::<String>,
        private_code: readable_code::generate(PRIVATE_CODE_LENGTH),
        decision_alerted_at: None::<laravel::time::Timestamp>,
        ..from.replicate()
    })
    .await?;
    departure.vehicles().attach(&boat).await?;
    departure.load(Departure::tour_package).await?;
    audit::created(None, AuditAction::DepartureCreated, &departure).await?;

    Ok(departure)
}

/// The only booking of a group's trip.
pub async fn booking_of(departure_id: u64) -> laravel::Result<Option<Booking>> {
    Booking::query()
        .with(Booking::guests)
        .filter(Booking::departure_id.eq(departure_id))
        .order_by(Booking::id.asc())
        .first()
        .await
}

/// Cancel the trips of groups who never paid or who cancelled, a day after nobody had a seat any more.
pub async fn clear_empty() -> laravel::Result<()> {
    let late = laravel::now().timestamp() - LATE_PAYMENT_HOURS.hours();
    let trips = Departure::query()
        .filter(
            Departure::boat_id.is_not_null()
                & Departure::created_at.le(late)
                & Departure::status.is_in([DepartureStatus::Scheduled, DepartureStatus::Confirmed]),
        )
        .order_by(Departure::id.asc())
        .get()
        .await?;

    for trip in trips {
        atomically(async || {
            let trip = departures::lock(trip.id).await?;
            let has_someone = match booking_of(trip.id).await? {
                // Someone may still count a payment that they sent...
                Some(booking) => {
                    booking.guests.iter().any(|guest| {
                        guest.cancelled_at.is_none()
                            && (guest.confirmed_at.is_some() || guest.held_until.is_some_and(|until| until > late))
                    }) || booking
                        .payments()
                        .filter(Payment::status.eq(PaymentStatus::Waiting))
                        .exists()
                        .await?
                }
                None => false,
            };

            if has_someone || trip.status.is_final() {
                return Ok(());
            }

            let mut empty = trip.clone();
            update!(empty {
                status: DepartureStatus::Cancelled,
                cancellation_reason: if trip.is_ride() {
                    "Nobody booked the van for this ride"
                } else {
                    "Nobody booked the boat for this trip"
                },
            })
            .await?;
            audit::changed(
                None,
                AuditAction::DepartureCancelled,
                &empty,
                Some(json!({ "status": trip.status })),
                json!({ "status": empty.status, "cancellation_reason": empty.cancellation_reason }),
            )
            .await
        })
        .await?;
    }

    Ok(())
}
