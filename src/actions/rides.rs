use std::borrow::Cow;
use std::collections::BTreeSet;

use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::audit::{self, Auditable};
use crate::actions::boats::{self, BOOKABLE_DAYS, PRIVATE_CODE_LENGTH};
use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::{atomically, date_changes, departures, packages, vehicles};
use crate::http::handlers::public::places::slug_of;
use crate::mail::long_day;
use crate::models::{
    AuditAction, AuditArea, BlackoutDate, BoatClosure, Company, Departure, DepartureStatus, GuestEmailKind,
    PackageStatus, Ride, TourPackage, User, Vehicle, VehicleKind,
};
use crate::{readable_code, tenancy, time_zones};

/// Guests choose a time on the hour or on the half hour.
const STEP_MINUTES: i16 = 30;

/// From when until when a van is needed.
type Span = (Timestamp, Timestamp);

/// What vans have to do, to find one that is free.
struct Openings {
    /// In the order in which they are taken.
    vans: Vec<(Vehicle, Vec<Span>)>,
    blackouts: Vec<BlackoutDate>,
}

impl Openings {
    /// Everything about these vans for pick-ups from one day to another, on this clock. `own` is a departure that
    /// doesn't stand in its own way.
    async fn of(
        vans: Vec<Vehicle>,
        time_zone: &str,
        first: Date,
        last: Date,
        own: Option<u64>,
    ) -> laravel::Result<Self> {
        let blackouts = BlackoutDate::query()
            .filter(BlackoutDate::starts_on.le(last) & BlackoutDate::ends_on.ge(first))
            .get()
            .await?;
        // A ride can begin on the day before its pick-up, and end days after it...
        let (first, last) = (first - 1.day(), last + 2.days());
        let ids: Vec<u64> = vans.iter().map(|van| van.id).collect();
        let trips = boats::trips_with(&ids, first, last).await?;
        let closures = BoatClosure::query()
            .filter(
                BoatClosure::vehicle_id.is_in(ids) & BoatClosure::starts_on.le(last) & BoatClosure::ends_on.ge(first),
            )
            .get()
            .await?;
        let mut openings = Vec::new();

        for van in vans {
            let mut busy = Vec::new();

            for trip in trips.iter().filter(|trip| Some(trip.id) != own) {
                if trip.vehicles.iter().any(|vehicle| vehicle.id == van.id) {
                    busy.push(trip.busy()?);
                }
            }

            for closure in closures.iter().filter(|closure| closure.vehicle_id == van.id) {
                busy.push((
                    time_zones::moment(time_zone, closure.starts_on, "00:00")?,
                    time_zones::moment(time_zone, closure.ends_on + 1.day(), "00:00")?,
                ));
            }

            openings.push((van, busy));
        }

        Ok(Self {
            vans: openings,
            blackouts,
        })
    }

    /// The first van that has a seat for everyone and nothing else to do.
    fn free_van(&self, (from, until): Span, guests: i32) -> Option<&Vehicle> {
        self.vans
            .iter()
            .find(|(van, busy)| {
                van.seats >= guests && !busy.iter().any(|(starts, ends)| *starts < until && from < *ends)
            })
            .map(|(van, _)| van)
    }

    fn runs_on(&self, day: Date) -> bool {
        !self.blackouts.iter().any(|blackout| blackout.covers(day))
    }
}

/// When a ride needs its van for a pick-up at this moment, with the empty drives (BR-19a).
fn span_of(ride: &Ride, pickup: Timestamp) -> Span {
    (
        pickup - i64::from(ride.minutes_before).minutes(),
        pickup + i64::from(ride.minutes + ride.minutes_after).minutes(),
    )
}

/// The free days and times of one ride, as guests can choose them.
pub struct Calendar<'a> {
    ride: &'a Ride,
    openings: Openings,
}

impl<'a> Calendar<'a> {
    /// Needs the package and the vans.
    pub async fn of(ride: &'a Ride) -> laravel::Result<Self> {
        let package = &ride.tour_package;
        let today = time_zones::today(&package.time_zone)?;
        let vans = ride.vans().into_iter().cloned().collect();

        Ok(Self {
            ride,
            openings: Openings::of(vans, &package.time_zone, today, today + BOOKABLE_DAYS.days(), None).await?,
        })
    }

    /// The days from today with at least one free time.
    pub fn days(&self, guests: i32) -> laravel::Result<Vec<Date>> {
        let today = time_zones::today(&self.ride.tour_package.time_zone)?;
        let mut free = Vec::new();

        for day in (0..=BOOKABLE_DAYS).map(|days| today + days.days()) {
            if self.free_times(day, guests).next().transpose()?.is_some() {
                free.push(day);
            }
        }

        Ok(free)
    }

    pub fn times(&self, day: Date, guests: i32) -> laravel::Result<Vec<String>> {
        self.free_times(day, guests).collect()
    }

    fn free_times(&self, day: Date, guests: i32) -> impl Iterator<Item = laravel::Result<String>> {
        let package = &self.ride.tour_package;

        pickup_times(self.ride)
            .filter(move |_| self.openings.runs_on(day))
            .filter_map(move |time| {
                let pickup = match time_zones::moment(&package.time_zone, day, &time) {
                    Ok(pickup) => pickup,
                    Err(error) => return Some(Err(error)),
                };
                let is_free =
                    is_open(package, pickup) && self.openings.free_van(span_of(self.ride, pickup), guests).is_some();

                is_free.then_some(Ok(time))
            })
    }
}

/// Every time of a day that guests can choose.
fn pickup_times(ride: &Ride) -> impl Iterator<Item = String> {
    let minutes = |time: &str| {
        Time::strptime("%H:%M", time).map_or(0, |time| i16::from(time.hour()) * 60 + i16::from(time.minute()))
    };
    let (first, last) = (minutes(&ride.first_pickup), minutes(&ride.last_pickup));

    (0..24 * 60)
        .step_by(STEP_MINUTES.unsigned_abs().into())
        .filter(move |minute| (first..=last).contains(minute))
        .map(|minute| format!("{:02}:{:02}", minute / 60, minute % 60))
}

/// Whether guests can still book a pick-up at this moment.
fn is_open(package: &TourPackage, pickup: Timestamp) -> bool {
    pickup - i64::from(package.booking_cutoff_hours).hours() > laravel::now().timestamp()
}

/// Every ride that wasn't removed, with its package and vans.
pub async fn all() -> laravel::Result<Vec<Ride>> {
    let mut rides = Ride::query()
        .with((Ride::tour_package, Ride::vehicles))
        .has_where(Ride::tour_package, TourPackage::status.ne(PackageStatus::Archived))
        .order_by(Ride::id.asc())
        .get()
        .await?;
    rides.sort_by_cached_key(|ride| ride.tour_package.title.to_lowercase());

    Ok(rides)
}

/// The rides that guests can book, in the order of their names.
pub async fn on_offer() -> laravel::Result<Vec<Ride>> {
    let mut rides = all().await?;
    rides.retain(|ride| ride.tour_package.status == PackageStatus::Published && ride.most_guests().is_some());

    Ok(rides)
}

/// Whether guests can book a ride of this company now.
pub async fn has_offers(company: &Company) -> laravel::Result<bool> {
    if !company.rents_vans {
        return Ok(false);
    }

    Ok(!on_offer().await?.is_empty())
}

/// The ride that goes the other way, if there is one.
pub fn way_back<'a>(ride: &Ride, rides: &'a [Ride]) -> Option<&'a Ride> {
    let same = |one: &str, other: &str| one.trim().to_lowercase() == other.trim().to_lowercase();
    let goes_to = ride.goes_to.as_deref()?;

    rides.iter().find(|other| {
        same(&other.starts_from, goes_to)
            && other
                .goes_to
                .as_deref()
                .is_some_and(|ends| same(ends, &ride.starts_from))
    })
}

/// The ride that a package belongs to, with its vans.
pub async fn of_package(package_id: u64) -> laravel::Result<Ride> {
    Ride::query()
        .with((Ride::tour_package, Ride::vehicles))
        .filter(Ride::tour_package_id.eq(package_id))
        .first()
        .await?
        .or_abort(404)
}

/// Lock the vans of a ride, and answer one that is free. `keep` is the van it has now, which goes first.
///
/// They are locked in the order of their IDs, so two people who do this never wait for each other. Lock a departure and
/// a package before them, never after.
async fn free_van(
    ride: &Ride,
    slot: &Slot<'_>,
    own: Option<u64>,
    keep: Option<u64>,
) -> laravel::Result<Option<Vehicle>> {
    let ids: BTreeSet<u64> = ride.vans().iter().map(|van| van.id).chain(keep).collect();
    let mut vans = Vec::new();

    for id in ids {
        let van = boats::lock(id).await?;

        if van.retired_at.is_none() || Some(van.id) == keep {
            vans.push(van);
        }
    }

    vans.sort_by_key(|van| (Some(van.id) != keep, van.seats, van.id));
    let openings = Openings::of(vans, slot.time_zone, slot.day, slot.day, own).await?;

    Ok(openings.free_van(slot.span, slot.guests).cloned())
}

/// What a van is wanted for.
struct Slot<'a> {
    time_zone: &'a str,
    day: Date,
    span: Span,
    guests: i32,
}

/// Make a departure for one group on this ride, at today's price, with the smallest free van that fits. The van is
/// theirs as soon as someone has a seat on it, so book in the same transaction (BR-19d).
///
/// The office can book until the van leaves, and at any time of the day.
pub async fn plan(
    actor: Option<&User>,
    package_id: u64,
    day: Date,
    time: &str,
    guests: i32,
) -> laravel::Result<Departure> {
    atomically(async || {
        let package = packages::lock(package_id).await?;
        let ride = of_package(package.id).await?;
        let is_offered = match actor {
            Some(_) => package.status != PackageStatus::Archived,
            None => package.status == PackageStatus::Published,
        };

        if !tenancy::company().await?.rents_vans || !is_offered {
            invalid!(status => "This ride isn't offered any more. Choose another one.");
        }

        let pickup = time_zones::moment(&package.time_zone, day, time)?;
        let is_open = match actor {
            Some(_) => pickup > laravel::now().timestamp(),
            None => is_open(&package, pickup) && pickup_times(&ride).any(|offered| offered == time),
        };

        if !is_open || day > time_zones::today(&package.time_zone)? + BOOKABLE_DAYS.days() {
            invalid!(time => "This time can't be booked any more. Choose another one.");
        }

        if let Some(message) = departures::blackout_message(day).await? {
            invalid!(day => message);
        }

        refuse_too_many(&ride, guests)?;
        let slot = Slot {
            time_zone: &package.time_zone,
            day,
            span: span_of(&ride, pickup),
            guests,
        };
        let Some(van) = free_van(&ride, &slot, None, None).await? else {
            invalid!(time => "No van is free at this time. Choose another time.");
        };
        let mut departure = create!(Departure {
            tour_package_id: package.id,
            status: DepartureStatus::Scheduled,
            departs_on: day,
            departure_time: time,
            min_pax: 1,
            capacity: van.seats,
            decision_on: day,
            is_private: true,
            private_code: readable_code::generate(PRIVATE_CODE_LENGTH),
            boat_id: van.id,
            own_price_centavos: package.base_price_centavos,
            included_guests: van.seats,
            extra_guest_centavos: 0,
            busy_from: slot.span.0,
            busy_until: slot.span.1,
        })
        .await?;
        departure.vehicles().attach(&van).await?;
        departure.load(Departure::tour_package).await?;
        audit::created(actor, AuditAction::DepartureCreated, &departure).await?;

        Ok(departure)
    })
    .await
}

fn refuse_too_many(ride: &Ride, guests: i32) -> laravel::Result<()> {
    match ride.most_guests() {
        None => invalid!(status => "No van does this ride now. Choose another one."),
        Some(most) if guests > most => {
            invalid!(guests => format!("Our largest van for this ride takes {most} guests."))
        }
        Some(_) => Ok(()),
    }
}

/// When a booked ride would need its van with a pick-up at another moment. It keeps the hours it was booked with.
fn shifted(ride: &Departure, pickup: Timestamp) -> laravel::Result<Span> {
    let (from, until) = ride.busy()?;
    let leaves = ride.leaves_at()?;

    Ok((
        pickup - leaves.duration_since(from),
        pickup + until.duration_since(leaves),
    ))
}

/// Move a ride to another day and time, with the same van if it is free then (D-148). `asked_by_guest` means that they
/// wanted it, so a move to a later day doesn't make it cheaper to cancel.
pub async fn move_to(
    actor: &User,
    departure_id: u64,
    day: Date,
    time: &str,
    asked_by_guest: bool,
) -> laravel::Result<()> {
    atomically(async || {
        let before = departures::lock(departure_id).await?;
        laravel::abort_unless(before.is_ride(), 404)?;

        if !before.takes_bookings()? {
            invalid!(day => "This ride can't move any more.");
        }

        if day == before.departs_on && time == before.departure_time {
            invalid!(day => "The pick-up is at this time already.");
        }

        let booking = boats::coming_on(&before).await?;
        let pickup = before.moment(day, time)?;

        if departures::blackout_message(day).await?.is_some() || pickup <= laravel::now().timestamp() {
            invalid!(day => "No van drives then. Choose another day or time.");
        }

        let ride = of_package(before.tour_package_id).await?;
        let slot = Slot {
            time_zone: &before.time_zone,
            day,
            span: shifted(&before, pickup)?,
            guests: i32::try_from(date_changes::active_guests(&booking).len())?,
        };
        let Some(van) = free_van(&ride, &slot, Some(before.id), before.boat_id).await? else {
            invalid!(time => "No van is free at this time. Choose another time.");
        };
        let mut after = before.clone();
        update!(after {
            departs_on: day,
            decision_on: day,
            departure_time: time,
            busy_from: slot.span.0,
            busy_until: slot.span.1,
        })
        .await?;
        give(&mut after, &van).await?;

        let email = NewEmail {
            kind: GuestEmailKind::Moved,
            subject: format!("Your ride is now on {}", long_day(day)),
            message: "The time of your ride has changed. Here are the new details.".to_owned(),
            once_key: None,
        };

        boats::moved(actor, booking, &before, &after, asked_by_guest, email).await
    })
    .await
}

/// Give a ride this van instead of the one it has. Lock both the departure and the van first.
async fn give(departure: &mut Departure, van: &Vehicle) -> laravel::Result<()> {
    if departure.boat_id == Some(van.id) {
        return Ok(());
    }

    update!(departure {
        boat_id: van.id,
        capacity: van.seats,
        included_guests: van.seats,
    })
    .await?;
    departure.vehicles().sync([van.id]).await?;

    Ok(())
}

/// Choose another van for a ride, such as when one breaks down. Any van of the company can help out.
pub async fn switch_van(actor: &User, departure_id: u64, van_id: u64) -> laravel::Result<()> {
    atomically(async || {
        let mut departure = departures::lock(departure_id).await?;
        laravel::abort_unless(departure.is_ride(), 404)?;

        if departure.status.is_final() {
            invalid!(vehicle_id => format!("This ride is {}, so its van can't change.", departure.status.word()));
        }

        let coming = guests_of(&departure).await?;
        let van = boats::lock(van_id).await?;

        if van.kind != VehicleKind::Road || van.retired_at.is_some() {
            invalid!(vehicle_id => "This van is out of use. Choose another one.");
        }

        if van.seats < coming {
            invalid!(vehicle_id => format!("{} is too small for {coming} guests. Choose another one.", van.name));
        }

        let before = vehicles::fleet(&departure).await?;
        give(&mut departure, &van).await?;

        if !boats::is_still_theirs(&departure).await? {
            invalid!(vehicle_id => format!("{} is busy at this time. Choose another one.", van.name));
        }

        let after = vehicles::fleet(&departure).await?;

        audit::updated(actor, AuditAction::DepartureVehiclesChanged, &before, &after).await
    })
    .await
}

/// The other vans that are free for this ride now, and have a seat for everyone.
pub async fn other_vans(departure: &Departure) -> laravel::Result<Vec<Vehicle>> {
    let coming = guests_of(departure).await?;
    let vans = Vehicle::query()
        .filter(Vehicle::kind.eq(VehicleKind::Road) & Vehicle::retired_at.is_null())
        .order_by(Vehicle::name.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;
    let day = departure.departs_on;
    let mut openings = Openings::of(vans, &departure.time_zone, day, day, Some(departure.id)).await?;
    let mut free = Vec::new();

    // One after the other, because each question answers the first free van...
    while let Some(van) = openings.free_van(departure.busy()?, coming).cloned() {
        openings.vans.retain(|(other, _)| other.id != van.id);

        if departure.boat_id != Some(van.id) {
            free.push(van);
        }
    }

    Ok(free)
}

/// The days of the coming year on which a van is free for this ride at the same time. Needs the package.
pub async fn free_days(departure: &Departure) -> laravel::Result<Vec<Date>> {
    let ride = of_package(departure.tour_package_id).await?;
    let today = departure.today()?;
    let vans = ride.vans().into_iter().cloned().collect();
    let openings = Openings::of(
        vans,
        &departure.time_zone,
        today,
        today + BOOKABLE_DAYS.days(),
        Some(departure.id),
    )
    .await?;
    let guests = guests_of(departure).await?;
    let mut free = Vec::new();

    for day in (0..=BOOKABLE_DAYS).map(|days| today + days.days()) {
        let pickup = departure.moment(day, &departure.departure_time)?;

        if openings.runs_on(day)
            && is_open(&departure.tour_package, pickup)
            && openings.free_van(shifted(departure, pickup)?, guests).is_some()
        {
            free.push(day);
        }
    }

    Ok(free)
}

/// How many guests a ride has to carry.
async fn guests_of(departure: &Departure) -> laravel::Result<i32> {
    let booking = boats::booking_of(departure.id).await?;
    let coming = booking
        .as_ref()
        .map_or(0, |booking| date_changes::active_guests(booking).len());

    Ok(i32::try_from(coming)?)
}

/// Make a ride like this one on another day at the same time, for the guest of a ride that was cancelled. It keeps its
/// price.
pub async fn again_on(from: &Departure, day: Date) -> laravel::Result<Departure> {
    let ride = of_package(from.tour_package_id).await?;
    let pickup = from.moment(day, &from.departure_time)?;

    if !is_open(&from.tour_package, pickup) || departures::blackout_message(day).await?.is_some() {
        invalid!(day => "This day is no longer available. Choose another one.");
    }

    let slot = Slot {
        time_zone: &from.time_zone,
        day,
        span: shifted(from, pickup)?,
        guests: guests_of(from).await?,
    };
    let Some(van) = free_van(&ride, &slot, None, None).await? else {
        invalid!(day => "No van is free on this day any more. Choose another one.");
    };
    let mut departure = create!(Departure {
        status: DepartureStatus::Scheduled,
        departs_on: day,
        decision_on: day,
        cancellation_reason: None::<String>,
        private_code: readable_code::generate(PRIVATE_CODE_LENGTH),
        decision_alerted_at: None::<Timestamp>,
        boat_id: van.id,
        capacity: van.seats,
        included_guests: van.seats,
        busy_from: slot.span.0,
        busy_until: slot.span.1,
        ..from.replicate()
    })
    .await?;
    departure.vehicles().attach(&van).await?;
    departure.load(Departure::tour_package).await?;
    audit::created(None, AuditAction::DepartureCreated, &departure).await?;

    Ok(departure)
}

/// A ride with its price and vans, as the audit log keeps it.
#[derive(Serialize)]
struct Offer {
    ride: Ride,
}

impl Auditable for Offer {
    const AREA: AuditArea = AuditArea::Package;

    fn audit_id(&self) -> u64 {
        self.ride.tour_package_id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.ride.tour_package.title.as_str().into()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        let ride = &self.ride;
        let package = &ride.tour_package;

        Ok(json!({
            "title": package.title,
            "summary": package.summary,
            "status": package.status,
            "price_centavos": package.base_price_centavos,
            "inclusions": package.inclusions,
            "waiting": ride.waiting,
            "minutes": ride.minutes,
            "minutes_before": ride.minutes_before,
            "minutes_after": ride.minutes_after,
            "first_pickup": ride.first_pickup,
            "last_pickup": ride.last_pickup,
            "vehicles": ride.vans().iter().map(|van| &van.name).collect::<Vec<_>>(),
            "downpayment_percent": package.downpayment_percent.unwrap_or(100),
            "cancellation_fees": package.cancellation_fees,
            "booking_cutoff_hours": package.booking_cutoff_hours,
        }))
    }
}

/// Write down that a ride was added. Call it in the transaction that adds it.
pub async fn added(actor: &User, package_id: u64) -> laravel::Result<()> {
    let ride = of_package(package_id).await?;

    audit::created(Some(actor), AuditAction::RideAdded, &Offer { ride }).await
}

/// Write down what changed about a ride, from what it was before.
pub async fn changed(actor: &User, before: Ride) -> laravel::Result<()> {
    let ride = of_package(before.tour_package_id).await?;

    audit::updated(
        actor,
        AuditAction::RideUpdated,
        &Offer { ride: before },
        &Offer { ride },
    )
    .await
}

/// Take a ride off the list for good. Those that guests booked still run.
pub async fn remove(actor: &User, package_id: u64) -> laravel::Result<()> {
    atomically(async || {
        let mut package = packages::lock(package_id).await?;
        let ride = of_package(package.id).await?;

        if package.status == PackageStatus::Archived {
            return Ok(());
        }

        update!(package {
            status: PackageStatus::Archived,
            published_at: None::<Timestamp>,
        })
        .await?;

        audit::deleted(actor, AuditAction::RideRemoved, &Offer { ride }).await
    })
    .await
}

/// Whether guests have a seat on this ride that is still to come.
pub async fn has_guests(package_id: u64) -> laravel::Result<bool> {
    Ok(!guest_emails::affected_by(package_id).await?.is_empty())
}

/// The address of a new ride that no other package has.
pub async fn free_slug(title: &str) -> laravel::Result<String> {
    let start: String = slug_of(title).chars().take(100).collect();
    let start = match start.trim_matches('-') {
        "" => "ride",
        start => start,
    };

    for number in 1.. {
        let slug = match number {
            1 => start.to_owned(),
            _ => format!("{start}-{number}"),
        };

        if !TourPackage::query()
            .filter(TourPackage::slug.eq(&slug))
            .exists()
            .await?
        {
            return Ok(slug);
        }
    }

    unreachable!("there is always another number")
}
