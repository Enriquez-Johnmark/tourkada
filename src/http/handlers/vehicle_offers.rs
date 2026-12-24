use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::{atomically, audit, boats};
use crate::http::handlers::public;
use crate::http::handlers::public::places::slug_of;
use crate::mail::pesos;
use crate::models::{
    AuditAction, BoatPhoto, BoatTrip, PackageStatus, PortalPolicy, TourPackage, User, Vehicle, VehicleKind, VideoLink,
};
use crate::{tenancy, videos};

/// How a boat can be booked by one group, and what its page says.
#[laravel::input(fills = Vehicle)]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct OfferForm {
    #[serde(default)]
    is_offered: bool,
    #[validate(max_length(5000))]
    description: Option<String>,
    #[validate(max_length(40))]
    length: Option<String>,
    #[validate(between(0, 100))]
    cabins: Option<i32>,
    #[validate(between(1, 1000), label = "number of guests")]
    overnight_guests: Option<i32>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(4))]
    videos: Vec<VideoLink>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(30))]
    trips: Vec<TripPrice>,
}

/// What the whole boat costs for one of the company's trips.
#[laravel::input(fills = BoatTrip)]
pub struct TripPrice {
    #[validate(required, label = "trip")]
    tour_package_id: u64,
    #[validate(required, min_value(100).message("Enter at least ₱1."), max_value(1_000_000_000), label = "price")]
    price_centavos: i64,
    #[validate(required, between(1, 1000), label = "number of guests")]
    included_guests: i32,
    #[validate(required, between(0, 100_000_000), label = "price")]
    extra_guest_centavos: i64,
}

pub async fn edit(mut vehicle: Vehicle) -> laravel::Result<Page> {
    refuse_other_kinds(&vehicle).await?;
    vehicle.load((Vehicle::boat_photos, Vehicle::boat_trips)).await?;
    Ok(inertia::render(
        "vehicles/Offer",
        props! {
            "photos" => sorted_photos(&vehicle),
            "trips" => &*vehicle.boat_trips,
            "packages" => packages(&vehicle).await?,
            "url" => match vehicle.slug.as_deref().filter(|_| vehicle.is_offered) {
                Some(slug) => {
                    let company = tenancy::company().await?;
                    Some(format!("{}{}", tenancy::company_url(&company.slug), public::boats::path(slug)))
                }
                None => None,
            },
            "vehicle" => vehicle.without_relations(),
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    vehicle: Vehicle,
    Valid(form): Valid<OfferForm>,
) -> laravel::Result<Redirect> {
    refuse_other_kinds(&vehicle).await?;
    videos::check(&form.videos)?;

    atomically(async || {
        let before = boats::lock(vehicle.id).await?;
        let mut boat = before.clone();
        update!(boat {
            videos: Json(form.videos.clone()),
            slug: match (&before.slug, form.is_offered) {
                (None, true) => Some(free_slug(&before).await?),
                (slug, _) => slug.clone(),
            },
            ..&form
        })
        .await?;
        audit::updated(&actor, AuditAction::VehicleUpdated, &before, &boat).await?;
        save_trips(&actor, &boat, &form.trips).await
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

    Ok(redirect!(edit, &vehicle))
}

/// Only boats, and only while the company rents them out.
pub async fn refuse_other_kinds(vehicle: &Vehicle) -> laravel::Result<()> {
    laravel::abort_unless(
        vehicle.kind == VehicleKind::Boat && tenancy::company().await?.rents_boats,
        404,
    )
}

/// Only what the company rents out: its boats, its vans or both.
pub async fn refuse_unrented(vehicle: &Vehicle) -> laravel::Result<()> {
    let company = tenancy::company().await?;

    laravel::abort_unless(
        match vehicle.kind {
            VehicleKind::Boat => company.rents_boats,
            VehicleKind::Road => company.rents_vans,
        },
        404,
    )
}

/// The trips to choose from, and how many guests can come on each.
async fn packages(boat: &Vehicle) -> laravel::Result<Vec<Value>> {
    Ok(TourPackage::trips()
        .filter(TourPackage::status.ne(PackageStatus::Archived))
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?
        .iter()
        .map(|package| {
            json!({
                "id": package.id,
                "title": package.title,
                "days": package.itinerary.len().max(1),
                "is_published": package.status == PackageStatus::Published,
                "most": boat.guests_on(package),
            })
        })
        .collect())
}

/// A part of the address that no other boat has.
async fn free_slug(boat: &Vehicle) -> laravel::Result<String> {
    let slug = slug_of(&boat.name);
    let is_free = !slug.is_empty() && !Vehicle::query().filter(Vehicle::slug.eq(&slug)).exists().await?;

    Ok(match (is_free, slug.is_empty()) {
        (true, _) => slug,
        (_, true) => format!("boat-{}", boat.id),
        _ => format!("{slug}-{}", boat.id),
    })
}

async fn save_trips(actor: &User, boat: &Vehicle, prices: &[TripPrice]) -> laravel::Result<()> {
    let ids = prices.iter().map(|price| price.tour_package_id);
    let packages = TourPackage::trips().filter(TourPackage::id.is_in(ids)).get().await?;

    for (index, price) in prices.iter().enumerate() {
        let field = |name: &str| format!("trips.{index}.{name}");
        let Some(package) = packages.iter().find(|package| package.id == price.tour_package_id) else {
            invalid!(field("tour_package_id") => "Choose one of your trips.");
        };

        if prices[..index]
            .iter()
            .any(|other| other.tour_package_id == price.tour_package_id)
        {
            invalid!(field("tour_package_id") => "This trip is already on the list.");
        }

        let Some(most) = boat.guests_on(package) else {
            invalid!(field("tour_package_id") => "This trip has more than one day. Say first how many guests can sleep \
                on board.");
        };

        if price.included_guests > most {
            invalid!(field("included_guests") => format!("At most {most} guests can come on this trip."));
        }
    }

    if boat.is_offered && prices.is_empty() {
        invalid!(trips => "Add at least one trip with its price before guests can book this boat.");
    }

    let listed = |trips: &[BoatTrip]| -> Vec<Value> {
        trips
            .iter()
            .map(|trip| {
                json!([
                    trip.tour_package_id,
                    trip.price_centavos,
                    trip.included_guests,
                    trip.extra_guest_centavos
                ])
            })
            .collect()
    };
    let before = boat.boat_trips().order_by(BoatTrip::id.asc()).get().await?;
    boat.boat_trips().delete().await?;
    let mut after = Vec::new();

    for price in prices {
        after.push(
            create!(BoatTrip {
                vehicle_id: boat.id,
                ..price
            })
            .await?,
        );
    }

    if listed(&before) != listed(&after) {
        let named = |trips: &[BoatTrip]| -> Vec<String> {
            trips
                .iter()
                .map(|trip| {
                    let title = packages
                        .iter()
                        .find(|package| package.id == trip.tour_package_id)
                        .map_or("A trip that was taken off", |package| &package.title);

                    format!(
                        "{title}: {} for {} guests, {} for each extra guest",
                        pesos(trip.price_centavos),
                        trip.included_guests,
                        pesos(trip.extra_guest_centavos)
                    )
                })
                .collect()
        };
        audit::changed(
            Some(actor),
            AuditAction::VehicleUpdated,
            boat,
            Some(json!({ "trips": named(&before) })),
            json!({ "trips": named(&after) }),
        )
        .await?;
    }

    Ok(())
}

/// The photos of these boats, with the main one first.
pub fn sorted_photos(boat: &Vehicle) -> Vec<BoatPhoto> {
    let mut photos = boat.boat_photos.to_vec();
    photos.sort_by_key(|photo| (photo.position, photo.id));

    photos
}
