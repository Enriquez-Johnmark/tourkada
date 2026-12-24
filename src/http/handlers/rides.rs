use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::{atomically, package_photos, packages, rides};
use crate::http::handlers::packages::{countries_of, home, zones_of};
use crate::http::handlers::public;
use crate::models::{
    Company, DownpaymentType, PackageStatus, PortalPolicy, Ride, TourPackage, User, Vehicle, VehicleKind, ride_fees,
};
use crate::rules::Country;
use crate::{philippine_time, tenancy, time_zones};

/// What a price can have in it. Whatever isn't included, the page says so too.
const COSTS: [&str; 3] = ["Fuel", "Tolls", "Parking"];

/// A ride as the office describes it: where it goes, how long the van is away, and what it costs.
#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct RideForm {
    #[validate(required, max_length(70), label = "place")]
    starts_from: String,
    /// Nothing when the van stays with the guests for some hours.
    #[validate(max_length(70), label = "place")]
    goes_to: Option<String>,
    #[validate(required, between(15, 1440), label = "time")]
    minutes: i32,
    #[validate(required, between(0, 1440), label = "time")]
    minutes_before: i32,
    #[validate(required, between(0, 1440), label = "time")]
    minutes_after: i32,
    #[validate(required, date_format("%H:%M"), label = "time")]
    first_pickup: String,
    #[validate(required, date_format("%H:%M"), label = "time")]
    last_pickup: String,
    #[validate(required, min_value(100).message("Enter at least ₱1."), max_value(100_000_000), label = "price")]
    price_centavos: i64,
    #[serde(default)]
    #[validate(max_items(3), each(max_length(20)))]
    included: Vec<String>,
    #[validate(max_length(200), label = "price for waiting")]
    waiting: Option<String>,
    #[validate(max_length(1000))]
    description: Option<String>,
    #[serde(default)]
    #[validate(max_items(50), distinct, label = "vans")]
    vehicle_ids: Vec<u64>,
    #[validate(required, between(1, 100), label = "deposit")]
    downpayment_percent: i32,
    #[validate(required, between(1, 30), label = "number of days")]
    free_days: i32,
    #[validate(required, between(0, 720), label = "number of hours")]
    booking_cutoff_hours: i32,
    #[serde(default)]
    is_offered: bool,
    #[serde(default = "home")]
    #[validate(Country)]
    country: String,
    /// Needed for a country with several clocks.
    #[serde(default)]
    time_zone: String,
}

impl RideForm {
    fn title(&self) -> String {
        Ride::title(&self.starts_from, self.goes_to.as_deref(), self.minutes)
    }

    /// Which costs are in the price, or which aren't.
    fn costs(&self, are_included: bool) -> Vec<String> {
        COSTS
            .into_iter()
            .filter(|cost| self.included.iter().any(|included| included == cost) == are_included)
            .map(str::to_owned)
            .collect()
    }

    fn deposit(&self) -> (DownpaymentType, Option<i32>) {
        match self.downpayment_percent {
            100 => (DownpaymentType::Full, None),
            percent => (DownpaymentType::Percent, Some(percent)),
        }
    }

    /// Whose clock its pick-ups follow.
    fn clock(&self) -> laravel::Result<String> {
        let zones = time_zones::of(&self.country);

        match zones[..] {
            [zone] => Ok(zone.to_owned()),
            [] => Ok(philippine_time::TIME_ZONE.to_owned()),
            _ if zones.contains(&self.time_zone.as_str()) => Ok(self.time_zone.clone()),
            _ => invalid!(time_zone => "Choose whose time the ride uses."),
        }
    }

    /// Refuse what the fields can't see on their own, and answer the vans.
    async fn check(&self) -> laravel::Result<Vec<u64>> {
        if self.first_pickup > self.last_pickup {
            invalid!(last_pickup => "Choose a time after the first pick-up.");
        }

        let vans = Vehicle::query()
            .filter(
                Vehicle::id.is_in(self.vehicle_ids.iter().copied())
                    & Vehicle::kind.eq(VehicleKind::Road)
                    & Vehicle::retired_at.is_null(),
            )
            .get()
            .await?;

        if vans.len() < self.vehicle_ids.len() {
            invalid!(vehicle_ids => "Choose vans that are in use.");
        }

        if self.is_offered && vans.is_empty() {
            invalid!(vehicle_ids => "Choose at least one van before guests can book this ride.");
        }

        Ok(vans.iter().map(|van| van.id).collect())
    }
}

/// The company, while it rents out vans with a driver.
pub async fn company() -> laravel::Result<Company> {
    let company = tenancy::company().await?;
    laravel::abort_unless(company.rents_vans, 404)?;

    Ok(company)
}

pub async fn index() -> laravel::Result<Page> {
    company().await?;
    let rides: Vec<Value> = rides::all()
        .await?
        .iter()
        .map(|ride| {
            json!({
                "id": ride.id,
                "title": ride.tour_package.title,
                "price_centavos": ride.tour_package.base_price_centavos,
                "is_offered": ride.tour_package.status == PackageStatus::Published,
                "vans": ride.vans().iter().map(|van| &van.name).collect::<Vec<_>>(),
            })
        })
        .collect();

    Ok(inertia::render("rides/Index", props! { "rides" => rides }))
}

pub async fn create() -> laravel::Result<Page> {
    let company = company().await?;

    Ok(inertia::render(
        "rides/Create",
        props! {
            "vans" => vans().await?,
            "countries" => countries_of(&company),
            "time_zones" => zones_of(&company),
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<RideForm>,
) -> laravel::Result<Redirect> {
    company().await?;
    let ride = atomically(async || {
        let vans = form.check().await?;
        let title = form.title();
        let (downpayment_type, downpayment_percent) = form.deposit();
        let is_offered = form.is_offered;
        let package = create!(TourPackage {
            slug: rides::free_slug(&title).await?,
            title: title,
            is_ride: true,
            status: status_of(is_offered),
            published_at: is_offered.then(laravel::now),
            summary: form.description.clone(),
            country: form.country.clone(),
            time_zone: form.clock()?,
            itinerary: Vec::new(),
            inclusions: form.costs(true),
            exclusions: form.costs(false),
            meeting_point: form.starts_from.clone(),
            base_price_centavos: form.price_centavos,
            extra_rates: Vec::new(),
            downpayment_type: downpayment_type,
            downpayment_percent: downpayment_percent,
            non_refundable_centavos: 0,
            cancellation_fees: Some(Json(ride_fees(form.free_days))),
            min_pax: 1,
            max_pax: 1000,
            booking_cutoff_hours: form.booking_cutoff_hours,
            decision_days: 0,
        })
        .await?;
        let ride = create!(Ride {
            tour_package_id: package.id,
            starts_from: form.starts_from.clone(),
            goes_to: form.goes_to.clone(),
            minutes: form.minutes,
            minutes_before: form.minutes_before,
            minutes_after: form.minutes_after,
            first_pickup: form.first_pickup.clone(),
            last_pickup: form.last_pickup.clone(),
            waiting: form.waiting.clone(),
        })
        .await?;
        ride.vehicles().sync(vans).await?;
        rides::added(&actor, package.id).await?;

        Ok(ride)
    })
    .await?;
    inertia::flash("toast", "Ride added. Add a photo, so guests know what to expect.")?;

    Ok(redirect!(edit, &ride))
}

pub async fn edit(ride: Ride) -> laravel::Result<Page> {
    let company = company().await?;
    let ride = rides::of_package(ride.tour_package_id).await?;
    let package = &ride.tour_package;
    laravel::abort_if(package.status == PackageStatus::Archived, 404)?;
    let is_offered = package.status == PackageStatus::Published;
    let free_days = package
        .cancellation_fees
        .as_ref()
        .and_then(|fees| fees.first())
        .map_or(1, |step| step.days_before);

    Ok(inertia::render(
        "rides/Edit",
        props! {
            "ride" => json!({
                "id": ride.id,
                "starts_from": ride.starts_from,
                "goes_to": ride.goes_to,
                "minutes": ride.minutes,
                "minutes_before": ride.minutes_before,
                "minutes_after": ride.minutes_after,
                "first_pickup": ride.first_pickup,
                "last_pickup": ride.last_pickup,
                "price_centavos": package.base_price_centavos,
                "included": package.inclusions,
                "waiting": ride.waiting,
                "description": package.summary,
                "vehicle_ids": ride.vans().iter().map(|van| van.id).collect::<Vec<_>>(),
                "downpayment_percent": package.downpayment_percent.unwrap_or(100),
                "free_days": free_days,
                "booking_cutoff_hours": package.booking_cutoff_hours,
                "is_offered": is_offered,
                "country": package.country,
                "time_zone": package.time_zone,
            }),
            "title" => &package.title,
            "package_id" => package.id,
            "photos" => package_photos::all(package.id).await?,
            "url" => is_offered.then(|| {
                format!("{}{}", tenancy::company_url(&company.slug), public::rides::path(&package.slug))
            }),
            "vans" => vans().await?,
            "countries" => countries_of(&company),
            "time_zones" => zones_of(&company),
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    ride: Ride,
    Valid(form): Valid<RideForm>,
) -> laravel::Result<Redirect> {
    company().await?;
    atomically(async || {
        let mut package = packages::lock(ride.tour_package_id).await?;
        laravel::abort_if(package.status == PackageStatus::Archived, 404)?;
        let before = rides::of_package(package.id).await?;
        let vans = form.check().await?;
        let title = form.title();
        let time_zone = form.clock()?;
        let is_new_route = title != package.title;

        // Their booking and emails have the name of the ride...
        if (is_new_route || time_zone != package.time_zone) && rides::has_guests(package.id).await? {
            invalid!(starts_from => "Guests already booked this ride, so where it goes can't change. Add another ride \
                instead.");
        }

        let (downpayment_type, downpayment_percent) = form.deposit();
        update!(package {
            slug: if is_new_route {
                rides::free_slug(&title).await?
            } else {
                package.slug.clone()
            },
            title: title,
            status: status_of(form.is_offered),
            published_at: form
                .is_offered
                .then(|| package.published_at.unwrap_or_else(|| laravel::now().timestamp())),
            summary: form.description.clone(),
            country: form.country.clone(),
            time_zone: time_zone,
            inclusions: form.costs(true),
            exclusions: form.costs(false),
            meeting_point: form.starts_from.clone(),
            base_price_centavos: form.price_centavos,
            downpayment_type: downpayment_type,
            downpayment_percent: downpayment_percent,
            cancellation_fees: Some(Json(ride_fees(form.free_days))),
            booking_cutoff_hours: form.booking_cutoff_hours,
        })
        .await?;
        let mut after = before.clone();
        update!(after {
            starts_from: form.starts_from.clone(),
            goes_to: form.goes_to.clone(),
            minutes: form.minutes,
            minutes_before: form.minutes_before,
            minutes_after: form.minutes_after,
            first_pickup: form.first_pickup.clone(),
            last_pickup: form.last_pickup.clone(),
            waiting: form.waiting.clone(),
        })
        .await?;
        after.vehicles().sync(vans).await?;

        rides::changed(&actor, before).await
    })
    .await?;
    inertia::flash(
        "toast",
        if form.is_offered {
            "Saved. Your site shows it now."
        } else {
            "Saved."
        },
    )?;

    Ok(redirect!(edit, &ride))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, ride: Ride) -> laravel::Result<Redirect> {
    company().await?;
    rides::remove(&actor, ride.tour_package_id).await?;
    inertia::flash("toast", "Ride removed. Those that guests booked still run.")?;

    Ok(redirect!(index))
}

fn status_of(is_offered: bool) -> PackageStatus {
    if is_offered {
        PackageStatus::Published
    } else {
        PackageStatus::Draft
    }
}

/// The vans to choose from.
async fn vans() -> laravel::Result<Vec<Value>> {
    Ok(Vehicle::query()
        .filter(Vehicle::kind.eq(VehicleKind::Road) & Vehicle::retired_at.is_null())
        .order_by(Vehicle::name.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?
        .iter()
        .map(|van| json!({ "id": van.id, "name": van.name, "seats": van.seats }))
        .collect())
}
