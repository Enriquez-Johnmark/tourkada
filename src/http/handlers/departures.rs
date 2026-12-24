use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::{self, atomically, audit, boats, check_ins, pickups, rides, seats};
use crate::http::handlers::guest_lists::coming;
use crate::models::{
    AuditAction, Conversation, DateChange, Departure, DepartureStatus, LONGEST_TRIP_DAYS, PackageStatus, PortalPolicy,
    Role, TourPackage, TripReport, User, Vehicle,
};
use crate::{philippine_time, readable_code, tenancy, time_zones};

/// Too long to guess, because the link alone opens a private trip.
const PRIVATE_CODE_LENGTH: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[default]
    Upcoming,
    Past,
    Cancelled,
}

#[laravel::query]
pub struct DepartureFilters {
    #[default]
    show: Period,
    package: Option<u64>,
}

#[laravel::query]
pub struct PlanQuery {
    /// The conversation in which someone asked for a private trip.
    conversation: Option<u64>,
}

#[laravel::input(fills = Departure)]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct DepartureForm {
    #[validate(required, exists(TourPackage::id), label = "package")]
    tour_package_id: u64,
    #[validate(required, label = "date")]
    departs_on: Date,
    #[validate(required, date_format("%H:%M"))]
    departure_time: String,
    #[validate(required, min_value(1), max_value(1000), label = "minimum guests")]
    min_pax: i32,
    #[validate(
        required,
        gte(min_pax).message("The capacity can't be lower than the minimum number of guests."),
        max_value(1000)
    )]
    capacity: i32,
    #[validate(min_value(100).message("Leave it empty, or enter at least ₱1."), max_value(100_000_000), label = "price")]
    own_price_centavos: Option<i64>,
    #[validate(required, before_or_equal(departs_on), label = "decision date")]
    decision_on: Date,
    #[serde(default)]
    is_private: bool,
}

impl DepartureForm {
    fn moves(&self, departure: &Departure) -> bool {
        self.tour_package_id != departure.tour_package_id
            || self.departs_on != departure.departs_on
            || self.departure_time != departure.departure_time
    }

    /// The code of its link: the one it has, or a new one when it becomes private.
    fn private_code(&self, current: Option<String>) -> Option<String> {
        self.is_private
            .then(|| current.unwrap_or_else(|| readable_code::generate(PRIVATE_CODE_LENGTH)))
    }

    async fn check_package_and_date(&self) -> laravel::Result<()> {
        let package = actions::packages::lock_trip(self.tour_package_id).await?;

        if package.status == PackageStatus::Archived {
            invalid!(tour_package_id => "This package is archived. Restore it first, or choose another one.");
        }

        if time_zones::moment(&package.time_zone, self.departs_on, &self.departure_time)? <= laravel::now().timestamp()
        {
            invalid!(departs_on => "Choose a date and time that haven't passed.");
        }

        if let Some(message) = actions::departures::blackout_message(self.departs_on).await? {
            invalid!(departs_on => message);
        }

        Ok(())
    }
}

pub async fn index(Query(filters): Query<DepartureFilters>) -> laravel::Result<Page> {
    let today = philippine_time::today()?;
    let called_off = [DepartureStatus::Cancelled, DepartureStatus::Moved];
    let mut query = Departure::query().with(Departure::tour_package);

    if let Some(id) = filters.package {
        query = query.filter(Departure::tour_package_id.eq(id));
    }

    let query = match filters.show {
        Period::Upcoming => query
            .filter(Departure::departs_on.ge(today) & Departure::status.is_not_in(called_off))
            .order_by(Departure::departs_on.asc())
            .order_by(Departure::departure_time.asc()),
        Period::Past => query
            .filter(Departure::departs_on.lt(today) & Departure::status.is_not_in(called_off))
            .order_by(Departure::departs_on.desc())
            .order_by(Departure::departure_time.desc()),
        Period::Cancelled => query
            .filter(Departure::status.is_in(called_off))
            .order_by(Departure::departs_on.desc())
            .order_by(Departure::departure_time.desc()),
    };

    let departures = query
        .order_by(Departure::id.asc())
        .paginate(25)
        .await?
        .with_query_string();
    let ids: Vec<u64> = departures.items().iter().map(|departure| departure.id).collect();
    let seats = seats::taken(&ids).await?;
    let mut undecided = Vec::new();

    for departure in departures.items() {
        if departure.needs_decision(seats.get(&departure.id).map_or(0, |taken| taken.confirmed))? {
            undecided.push(departure.id);
        }
    }

    Ok(inertia::render(
        "departures/Index",
        props! {
            "seats" => seats,
            "undecided" => undecided,
            "departures" => departures,
            "packages" => package_names().await?,
            "package" => filters.package,
            "show" => filters.show,
        },
    ))
}

pub async fn create(Query(query): Query<PlanQuery>) -> laravel::Result<Page> {
    let conversation = match query.conversation {
        Some(id) => Conversation::find(id).await?,
        None => None,
    };

    Ok(inertia::render(
        "departures/Create",
        props! {
            "packages" => package_choices(None).await?,
            "today" => philippine_time::today()?,
            "wish" => conversation.and_then(|conversation| conversation.trip_request),
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<DepartureForm>,
) -> laravel::Result<Redirect> {
    let departure = atomically(async || {
        form.check_package_and_date().await?;

        let mut departure = create!(Departure {
            private_code: form.private_code(None),
            ..&form
        })
        .await?;
        departure.load(Departure::tour_package).await?;
        audit::created(Some(&actor), AuditAction::DepartureCreated, &departure).await?;

        Ok(departure)
    })
    .await?;

    inertia::flash("toast", "Departure saved as a draft.")?;

    Ok(redirect!(edit, &departure))
}

pub async fn edit(mut departure: Departure) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;
    let seats = seats::taken_on(&departure).await?;
    let others = overlapping(&departure).await?;

    Ok(inertia::render(
        "departures/Edit",
        props! {
            "packages" => package_choices(Some(departure.tour_package_id)).await?,
            "today" => philippine_time::today()?,
            "has_left" => departure.has_left()?,
            "staff" => staff_choices(&departure, &others).await?,
            "vehicles" => vehicle_choices(&departure, &others).await?,
            "needs_decision" => departure.needs_decision(seats.confirmed)?,
            "has_date_change" => has_date_change(departure.id).await?,
            "seats" => seats,
            "takes_bookings" => departure.takes_bookings()?,
            "reports" => TripReport::query().filter(TripReport::departure_id.eq(departure.id)).count().await?,
            "unmarked" => check_ins::unmarked(&departure).await?,
            "group_chat_url" => departure.group_chat_url.clone(),
            "private_link" => match &departure.private_code {
                Some(code) if departure.boat_id.is_none() => Some(format!(
                    "{}/book/{}?private={code}",
                    tenancy::company_url(&tenancy::company().await?.slug),
                    departure.id
                )),
                _ => None,
            },
            "boat" => match departure.boat_id {
                Some(id) => Vehicle::find(id).await?.map(|boat| boat.name),
                None => None,
            },
            "group" => group_of(&departure).await?,
            // The vans that could do this ride instead...
            "other_vans" => if departure.is_ride() && !departure.status.is_final() {
                rides::other_vans(&departure)
                    .await?
                    .iter()
                    .map(|van| json!({ "id": van.id, "name": van.name, "seats": van.seats }))
                    .collect::<Vec<Value>>()
            } else {
                Vec::new()
            },
            "departure" => departure,
        },
    ))
}

/// Who has the boat or van of this departure to themselves, and where a van takes them.
async fn group_of(departure: &Departure) -> laravel::Result<Option<Value>> {
    if departure.boat_id.is_none() {
        return Ok(None);
    }

    let Some(booking) = boats::booking_of(departure.id).await? else {
        return Ok(None);
    };
    let guests: Vec<_> = coming(&booking, true).collect();

    Ok(guests.first().map(|lead| {
        json!({
            "booking_id": booking.id,
            "reference": booking.reference,
            "name": lead.name(),
            "contact_number": lead.contact_number,
            "guests": guests.len(),
            "is_held": lead.confirmed_at.is_none(),
            "ride": pickups::ride_of(&booking, departure),
        })
    }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<DepartureForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let before = actions::departures::lock(departure.id).await?;

        if before.status.is_final() {
            invalid!(status => format!("This departure is {}, so it can't be changed.", before.status.word()));
        }

        if before.boat_id.is_some() {
            invalid!(status => "A group has this boat or van to itself. You can only move the trip to another day.");
        }

        if form.moves(&before) {
            if before.status != DepartureStatus::Draft {
                invalid!(status => "The package, date and time can't change once a departure is scheduled. \
                    Move its guests to another departure instead.");
            }

            form.check_package_and_date().await?;
        }

        if form.is_private != before.is_private && before.status != DepartureStatus::Draft {
            invalid!(status => "Who can book can't change once a departure is scheduled.");
        }

        if form.capacity < before.capacity {
            let taken = seats::taken_on(&before).await?.total();

            if i64::from(form.capacity) < taken {
                invalid!(capacity => format!("{taken} seats are taken, so the capacity can't be lower than that."));
            }
        }

        let mut changed = before.clone();
        update!(changed {
            private_code: form.private_code(before.private_code.clone()),
            ..&form
        })
        .await?;
        changed.load(Departure::tour_package).await?;

        if form.moves(&before) {
            let ids = changed
                .vehicles()
                .get()
                .await?
                .iter()
                .map(|vehicle| vehicle.id)
                .collect();
            actions::boats::refuse_booked(&changed, &ids).await?;
        }

        audit::updated(&actor, AuditAction::DepartureUpdated, &before, &changed).await
    })
    .await?;

    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(edit, &departure))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, departure: Departure) -> laravel::Result<Redirect> {
    actions::departures::delete_draft(&actor, departure.id).await?;
    inertia::flash("toast", "The draft was deleted.")?;

    Ok(redirect!(index))
}

async fn has_date_change(id: u64) -> laravel::Result<bool> {
    DateChange::query()
        .filter(DateChange::departure_id.eq(id))
        .exists()
        .await
}

/// Every package, for filtering departures.
pub async fn package_names() -> laravel::Result<Vec<Value>> {
    let packages = TourPackage::trips()
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?;

    Ok(packages
        .iter()
        .map(|package| json!({ "id": package.id, "title": package.title }))
        .collect())
}

/// The packages a departure can use, with the values a new departure starts from.
pub async fn package_choices(current: Option<u64>) -> laravel::Result<Vec<Value>> {
    let mut choices = TourPackage::status.ne(PackageStatus::Archived);

    if let Some(id) = current {
        choices |= TourPackage::id.eq(id);
    }

    let packages = TourPackage::trips()
        .filter(choices)
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?;

    Ok(packages
        .iter()
        .map(|package| {
            json!({
                "id": package.id,
                "title": package.title,
                "status": package.status,
                "departure_time": package.departure_time,
                "time_zone": package.time_zone,
                "min_pax": package.min_pax,
                "max_pax": package.max_pax,
                "decision_days": package.decision_days,
                "base_price_centavos": package.base_price_centavos,
            })
        })
        .collect())
}

/// The other trips on the same days, with who runs them and what carries their guests.
async fn overlapping(departure: &Departure) -> laravel::Result<Vec<Departure>> {
    let last_day = departure.last_day();
    let others = Departure::query()
        .with((Departure::tour_package, Departure::staff, Departure::vehicles))
        .filter(
            Departure::id.ne(departure.id)
                & Departure::departs_on.between(departure.departs_on - LONGEST_TRIP_DAYS.days(), last_day)
                & Departure::status.is_in([
                    DepartureStatus::Draft,
                    DepartureStatus::Scheduled,
                    DepartureStatus::Confirmed,
                ]),
        )
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .get()
        .await?;

    Ok(others.into_iter().filter(|other| other.overlaps(departure)).collect())
}

/// Those of the other trips that need the same person or vehicle.
fn trips_of(others: &[Departure], needs_it: impl Fn(&Departure) -> bool) -> Vec<Value> {
    others
        .iter()
        .filter(|other| needs_it(other))
        .map(|other| {
            json!({
                "id": other.id,
                "title": other.tour_package.title,
                "departs_on": other.departs_on,
                "departure_time": other.departure_time,
                "time_zone": other.time_zone,
            })
        })
        .collect()
}

/// Everything that can carry the guests of this departure.
async fn vehicle_choices(departure: &Departure, others: &[Departure]) -> laravel::Result<Vec<Value>> {
    let assigned: Vec<u64> = departure
        .vehicles()
        .get()
        .await?
        .iter()
        .map(|vehicle| vehicle.id)
        .collect();
    let vehicles = Vehicle::query()
        .filter(Vehicle::retired_at.is_null() | Vehicle::id.is_in(assigned.iter().copied()))
        .order_by(Vehicle::name.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;

    Ok(vehicles
        .iter()
        .map(|vehicle| {
            json!({
                "id": vehicle.id,
                "name": vehicle.name,
                "kind": vehicle.kind,
                "seats": vehicle.seats,
                "is_assigned": assigned.contains(&vehicle.id),
                "is_retired": vehicle.retired_at.is_some(),
                "other_trips": trips_of(others, |other| other.vehicles.iter().any(|used| used.id == vehicle.id)),
            })
        })
        .collect())
}

/// Everyone who can run this departure, with the other trips they have on the same days.
async fn staff_choices(departure: &Departure, others: &[Departure]) -> laravel::Result<Vec<Value>> {
    let assigned: Vec<u64> = departure.staff().get().await?.iter().map(|user| user.id).collect();
    let people = User::query()
        .filter(
            (User::suspended_at.is_null() & User::role.is_in([Role::Admin, Role::Manager, Role::FieldStaff]))
                | User::id.is_in(assigned.iter().copied()),
        )
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .get()
        .await?;

    Ok(people
        .iter()
        .map(|person| {
            json!({
                "id": person.id,
                "name": person.name,
                "role": person.role,
                "is_assigned": assigned.contains(&person.id),
                "is_suspended": person.suspended_at.is_some(),
                "other_trips": trips_of(others, |other| other.staff.iter().any(|user| user.id == person.id)),
            })
        })
        .collect())
}
