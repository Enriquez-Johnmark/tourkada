use laravel::db::Builder;
use laravel::head::schema::Breadcrumbs;
use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::reviews;
use crate::http::handlers::public::tours::photos_of;
use crate::http::handlers::public::{self, posts, tours};
use crate::models::{PackagePhoto, PackageStatus, PlaceText, TourPackage};
use crate::{pictures, tenancy};

/// How many photos of its trips a place shows.
const PHOTOS: usize = 8;

/// Where some packages go. It has a page for as long as one of them is published.
pub struct Place {
    pub name: String,
    pub slug: String,
    pub packages: Vec<TourPackage>,
}

/// Every place with a page.
pub async fn all() -> laravel::Result<Vec<Place>> {
    of(TourPackage::query().filter(TourPackage::status.eq(PackageStatus::Published))).await
}

/// The places of these packages, in the order of the alphabet.
pub async fn of(packages: Builder<TourPackage>) -> laravel::Result<Vec<Place>> {
    let packages = packages
        .filter(TourPackage::place.is_not_null())
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?;
    let mut places: Vec<Place> = Vec::new();

    for package in packages {
        let Some(name) = package.place.clone() else { continue };
        let slug = slug_of(&name);

        match places.iter_mut().find(|place| place.slug == slug) {
            Some(place) => place.packages.push(package),
            // A name without letters or numbers has no address...
            None if slug.is_empty() => {}
            None => places.push(Place {
                name,
                slug,
                packages: vec![package],
            }),
        }
    }

    places.sort_by(|one, other| one.slug.cmp(&other.slug));

    Ok(places)
}

/// The last part of a place's address, which is also how a post names it.
pub fn slug_of(name: &str) -> String {
    name.ascii().slug()
}

/// The address of a place's page.
pub fn path(slug: &str) -> String {
    format!("/places/{slug}")
}

/// Places to go to, for the first page. One place alone is no choice, so then there are none.
pub async fn to_choose_from() -> laravel::Result<Vec<Value>> {
    let places = all().await?;

    if places.len() < 2 {
        return Ok(Vec::new());
    }

    in_list(&places).await
}

async fn in_list(places: &[Place]) -> laravel::Result<Vec<Value>> {
    let ids = places
        .iter()
        .flat_map(|place| &place.packages)
        .map(|package| package.id);
    let photos = photos_of(ids).await?;

    Ok(places
        .iter()
        .map(|place| {
            let photo = |turn: usize| {
                place
                    .packages
                    .iter()
                    .find_map(|package| photos.get(&package.id)?.get(turn))
            };

            json!({
                "name": place.name,
                "slug": place.slug,
                "trips": place.packages.len(),
                // The main photos are on the cards of the trips, often on the same page...
                "photo": photo(1).or_else(|| photo(0)),
            })
        })
        .collect())
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let mut places = all().await?;
    let index = places.iter().position(|place| place.slug == slug).or_abort(404)?;
    let place = places.remove(index);
    let company = tenancy::company().await?;
    let text = PlaceText::query()
        .filter(PlaceText::slug.eq(&place.slug))
        .first()
        .await?;
    let ids: Vec<u64> = place.packages.iter().map(|package| package.id).collect();
    let tours = tours::at(&place.packages).await?;
    let by_package = photos_of(ids.iter().copied()).await?;
    let photos = more_photos(by_package.values());
    let ratings = reviews::ratings().await?;
    let score = reviews::score(&reviews::sum(ids.iter().filter_map(|id| ratings.get(id))))?;

    head::merge(about_place(
        &tenancy::company_url(&company.slug),
        &company.name,
        &place,
        photos
            .first()
            .copied()
            .or_else(|| by_package.values().find_map(|photos| photos.first())),
    ));

    if let Some(photo) = photos.first() {
        let sizes = match photos.len() {
            1 => "92vw",
            _ => "(min-width: 768px) 62vw, 80vw",
        };
        head::merge(Head::new().link(pictures::preload(&photo.name, photo.width, sizes)));
    }

    Ok(inertia::render(
        "public/Place",
        props! {
            "place" => json!({ "name": place.name, "slug": place.slug }),
            "text" => text.map(|text| text.body),
            "tours" => tours,
            "photos" => photos,
            "score" => score,
            "reviews" => public::reviews::newest(Some(&ids)).await?,
            "posts" => posts::about(&place.slug).await?,
            "others" => in_list(&places).await?,
            "can_book" => company.takes_online_bookings,
        },
    ))
}

/// Photos beside the main ones, which the trips below show already. Each trip gives its next one in turn.
fn more_photos<'a>(by_package: impl Iterator<Item = &'a Vec<PackagePhoto>>) -> Vec<&'a PackagePhoto> {
    let mut photos: Vec<(usize, &PackagePhoto)> = by_package
        .flat_map(|photos| photos.iter().enumerate().skip(1))
        .collect();
    photos.sort_by_key(|(turn, _)| *turn);

    photos.into_iter().take(PHOTOS).map(|(_, photo)| photo).collect()
}

/// What search engines and shared links say about a place.
fn about_place(site: &str, company: &str, place: &Place, photo: Option<&PackagePhoto>) -> Head {
    let titles: Vec<&str> = place.packages.iter().map(|package| package.title.as_str()).collect();
    let mut head = Head::new()
        .title(format!("Trips in {}", place.name))
        .description(format!(
            "Go to {} with {company}: {}. See the dates, prices and seats left.",
            place.name,
            titles.join(", ")
        ))
        .canonical()
        .og_type(OgType::Website)
        .schema(
            Breadcrumbs::new()
                .item("Trips", format!("{site}/"))
                .item(&place.name, format!("{site}{}", path(&place.slug))),
        );

    if let Some(photo) = photo
        && let Some(file) = pictures::files(&photo.name, photo.width).pop()
    {
        head = head.og_image(OgImage::new(format!("{site}/pictures/{file}")).alt(&photo.description));
    }

    head
}
