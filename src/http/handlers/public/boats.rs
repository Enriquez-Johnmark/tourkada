use laravel::head::schema::{self, Breadcrumbs, Offer, Product};
use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::actions::boats::{self, Calendar};
use crate::http::handlers::vehicle_offers::sorted_photos;
use crate::models::{BoatTrip, Company, TourPackage, Vehicle};
use crate::{pictures, tenancy, videos};

#[laravel::query]
pub struct BoatQuery {
    /// The address of the trip that someone came from.
    #[default]
    trip: String,
}

pub fn path(slug: &str) -> String {
    format!("/boats/{slug}")
}

/// The company, while it rents out whole boats.
pub async fn company() -> laravel::Result<Company> {
    let company = tenancy::company().await?;
    laravel::abort_unless(company.rents_boats, 404)?;

    Ok(company)
}

/// A boat that guests can book, with its trips and photos.
pub async fn find(slug: &str) -> laravel::Result<Vehicle> {
    boats::on_offer()
        .await?
        .into_iter()
        .find(|boat| boat.slug.as_deref() == Some(slug))
        .or_abort(404)
}

pub async fn index() -> laravel::Result<Page> {
    let company = company().await?;
    let boats = boats::on_offer().await?;
    head::merge(
        Head::new()
            .title("Private boats")
            .description(format!(
                "Book a whole boat of {} for only your group: see the boats, the prices and the free days.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render(
        "public/Boats",
        props! { "boats" => boats.iter().map(card).collect::<Vec<Value>>() },
    ))
}

pub async fn show(Params(slug): Params<String>, Query(query): Query<BoatQuery>) -> laravel::Result<Page> {
    let company = company().await?;
    let boat = find(&slug).await?;
    let calendar = Calendar::of_the_year(boat.id).await?;
    let mut trips = Vec::new();

    for trip in boats::trips_on_offer(&boat) {
        trips.push(about_trip(&boat, trip, &calendar.free_days(&trip.tour_package)?));
    }

    let photos: Vec<Value> = sorted_photos(&boat)
        .iter()
        .map(|photo| {
            json!({
                "id": photo.id,
                "name": photo.name,
                "width": photo.width,
                "height": photo.height,
                "description": photo.description,
            })
        })
        .collect();
    head::merge(about_boat(&company, &boat));

    Ok(inertia::render(
        "public/Boat",
        props! {
            "boat" => json!({
                "slug": boat.slug,
                "name": boat.name,
                "description": boat.description,
                "length": boat.length,
                "cabins": boat.cabins,
                "guests": boat.seats,
                "overnight_guests": boat.overnight_guests,
                "videos": videos::players(&boat.videos),
            }),
            "photos" => photos,
            "chosen" => trips.iter().position(|trip| trip["slug"] == query.trip.as_str()).unwrap_or(0),
            "trips" => trips,
            "can_book" => company.takes_online_bookings,
        },
    ))
}

/// The boats that sail this trip for one group, for the trip's own page.
pub async fn for_trip(company: &Company, package: &TourPackage) -> laravel::Result<Vec<Value>> {
    if !company.rents_boats {
        return Ok(Vec::new());
    }

    Ok(boats::on_offer()
        .await?
        .iter()
        .filter_map(|boat| {
            let trip = boats::trips_on_offer(boat)
                .into_iter()
                .find(|trip| trip.tour_package_id == package.id)?;
            let mut card = card(boat);
            card["price"] = price(boat, trip);

            Some(card)
        })
        .collect())
}

/// A boat in a list, with its lowest price.
fn card(boat: &Vehicle) -> Value {
    let trips = boats::trips_on_offer(boat);

    json!({
        "slug": boat.slug,
        "name": boat.name,
        "description": boat.description,
        "guests": boat.seats,
        "overnight_guests": boat.overnight_guests,
        "photo": sorted_photos(boat).into_iter().next(),
        "price": trips.first().map(|trip| price(boat, trip)),
        "trips": trips.iter().map(|trip| &trip.tour_package.title).collect::<Vec<_>>(),
    })
}

fn price(boat: &Vehicle, trip: &BoatTrip) -> Value {
    let most = boat.guests_on(&trip.tour_package).unwrap_or(boat.seats);

    json!({
        "price_centavos": trip.price_centavos,
        "included_guests": trip.included_guests.min(most),
        "extra_guest_centavos": trip.extra_guest_centavos,
        "most": most,
    })
}

fn about_trip(boat: &Vehicle, trip: &BoatTrip, days: &[Date]) -> Value {
    let package = &trip.tour_package;

    json!({
        "slug": package.slug,
        "title": package.title,
        "days": package.itinerary.len().max(1),
        "departure_time": package.departure_time,
        "time_zone": package.time_zone,
        "price": price(boat, trip),
        "free_days": days,
    })
}

/// What search engines and shared links say about a boat.
fn about_boat(company: &Company, boat: &Vehicle) -> Head {
    let site = tenancy::company_url(&company.slug);
    let page = format!("{site}{}", path(boat.slug.as_deref().unwrap_or_default()));
    let description = match &boat.description {
        Some(text) => text.lines().next().unwrap_or_default().chars().take(160).collect(),
        None => format!("Book {} for only your group with {}.", boat.name, company.name),
    };
    let mut product = Product::new().name(&boat.name).description(&description);
    let mut head = Head::new()
        .title(&boat.name)
        .description(&description)
        .canonical()
        .og_type(OgType::Website);

    if let Some(trip) = boats::trips_on_offer(boat).first() {
        let price = trip.price_centavos;
        product = product.offers(
            Offer::new()
                .price(format!("{}.{:02}", price / 100, price % 100))
                .currency("PHP")
                .url(&page)
                .availability(schema::Availability::InStock),
        );
    }

    if let Some(photo) = sorted_photos(boat).first() {
        if let Some(file) = photo.files().pop() {
            let url = format!("{site}/pictures/{file}");
            head = head.og_image(OgImage::new(&url).alt(&photo.description));
            product = product.image(url);
        }

        head = head.link(pictures::preload(
            &photo.name,
            photo.width,
            "(min-width: 768px) 62vw, 80vw",
        ));
    }

    head.schema(product).schema(
        Breadcrumbs::new()
            .item("Private boats", format!("{site}/boats"))
            .item(&boat.name, page),
    )
}
