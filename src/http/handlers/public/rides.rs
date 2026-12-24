use laravel::head::schema::{self, Breadcrumbs, Offer, Product};
use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::actions::rides::{self, Calendar};
use crate::http::handlers::public::tours;
use crate::http::handlers::rides::company;
use crate::mail::pesos;
use crate::models::{Company, PackagePhoto, Ride};
use crate::tenancy;

/// What someone chose so far. The page asks again when it changes.
#[laravel::query]
pub struct RideQuery {
    pub day: Option<Date>,
    pub time: Option<String>,
    pub guests: Option<i32>,
}

pub fn path(slug: &str) -> String {
    format!("/vans/{slug}")
}

/// A ride that guests can book, with its package and vans.
pub async fn find(slug: &str) -> laravel::Result<Ride> {
    rides::on_offer()
        .await?
        .into_iter()
        .find(|ride| ride.tour_package.slug == slug)
        .or_abort(404)
}

pub async fn index() -> laravel::Result<Page> {
    let company = company().await?;
    let rides = rides::on_offer().await?;
    let mut photos = tours::photos_of(rides.iter().map(|ride| ride.tour_package_id)).await?;
    let cards: Vec<Value> = rides
        .iter()
        .map(|ride| {
            let photo = photos
                .remove(&ride.tour_package_id)
                .and_then(|photos| photos.into_iter().next());
            let mut card = about(ride);
            card["photo"] = json!(photo);

            card
        })
        .collect();
    head::merge(
        Head::new()
            .title("Private vans")
            .description(format!(
                "Book a private van with a driver from {}: one price for the whole van, for each ride.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render("public/Rides", props! { "rides" => cards }))
}

pub async fn show(Params(slug): Params<String>, Query(query): Query<RideQuery>) -> laravel::Result<Page> {
    let company = company().await?;
    let ride = find(&slug).await?;
    let guests = guests_of(&ride, query.guests)?;
    let calendar = Calendar::of(&ride).await?;
    let days = calendar.days(guests)?;
    let day = query.day.filter(|day| days.contains(day));
    let times = match day {
        Some(day) => calendar.times(day, guests)?,
        None => Vec::new(),
    };
    let photos = tours::photos_of([ride.tour_package_id])
        .await?
        .remove(&ride.tour_package_id)
        .unwrap_or_default();
    head::merge(about_ride(&company, &ride, photos.first()));

    Ok(inertia::render(
        "public/Ride",
        props! {
            "ride" => about(&ride),
            "photos" => photos,
            "free_days" => days,
            "day" => day,
            "times" => times,
            "guests" => guests,
            "can_book" => company.takes_online_bookings,
        },
    ))
}

/// As many as they said, or two, and never more than fit.
pub fn guests_of(ride: &Ride, asked: Option<i32>) -> laravel::Result<i32> {
    let most = ride.most_guests().or_abort(404)?;

    Ok(asked.unwrap_or(2).clamp(1, most))
}

/// What the pages say about a ride. Never the empty drives, which only the office needs.
pub fn about(ride: &Ride) -> Value {
    let package = &ride.tour_package;

    json!({
        "slug": package.slug,
        "title": package.title,
        "description": package.summary,
        "starts_from": ride.starts_from,
        "goes_to": ride.goes_to,
        "minutes": ride.minutes,
        "waiting": ride.waiting,
        "included": package.inclusions,
        "not_included": package.exclusions,
        "price_centavos": package.base_price_centavos,
        "most": ride.most_guests(),
        "time_zone": package.time_zone,
    })
}

/// What search engines and shared links say about a ride.
fn about_ride(company: &Company, ride: &Ride, photo: Option<&PackagePhoto>) -> Head {
    let site = tenancy::company_url(&company.slug);
    let package = &ride.tour_package;
    let page = format!("{site}{}", path(&package.slug));
    let price = package.base_price_centavos;
    let description = format!(
        "{} by private van with {}. {} for the whole van, for up to {} guests.",
        package.title,
        company.name,
        pesos(price),
        ride.most_guests().unwrap_or_default()
    );
    let mut product = Product::new().name(&package.title).description(&description).offers(
        Offer::new()
            .price(format!("{}.{:02}", price / 100, price % 100))
            .currency("PHP")
            .url(&page)
            .availability(schema::Availability::InStock),
    );
    let mut head = Head::new()
        .title(&package.title)
        .description(&description)
        .canonical()
        .og_type(OgType::Website);

    if let Some(file) = photo.and_then(|photo| photo.files().pop()) {
        let url = format!("{site}/pictures/{file}");
        head = head.og_image(OgImage::new(&url).alt(photo.map_or("", |photo| &photo.description)));
        product = product.image(url);
    }

    head.schema(product).schema(
        Breadcrumbs::new()
            .item("Private vans", format!("{site}/vans"))
            .item(&package.title, page),
    )
}
