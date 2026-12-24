use laravel::db::Builder;
use laravel::head::schema::Breadcrumbs;
use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::reviews;
use crate::http::handlers::public::tours::photos_of;
use crate::http::handlers::public::{self, posts, tours};
use crate::models::{PackagePhoto, PackageStatus, PlaceText, TourPackage, TripReach};
use crate::{countries, pictures, tenancy};

/// How many photos of its trips a place shows.
const PHOTOS: usize = 8;

/// Where some packages go: a place, or a whole country. It has a page for as long as one of them is published.
pub struct Place {
    pub name: String,
    pub slug: String,
    pub packages: Vec<TourPackage>,
}

fn published() -> Builder<TourPackage> {
    TourPackage::query().filter(TourPackage::status.eq(PackageStatus::Published))
}

/// Every place with a page.
pub async fn all() -> laravel::Result<Vec<Place>> {
    of(published()).await
}

/// The places of these packages, in the order of the alphabet.
pub async fn of(packages: Builder<TourPackage>) -> laravel::Result<Vec<Place>> {
    let packages = packages
        .filter(TourPackage::place.is_not_null())
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?;

    Ok(group(packages))
}

/// The same, for packages that someone already has.
pub fn group(packages: Vec<TourPackage>) -> Vec<Place> {
    group_by(packages, |package| package.place.clone())
}

/// Every country that a published trip goes to.
pub async fn all_countries() -> laravel::Result<Vec<Place>> {
    let packages = published()
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?;

    Ok(group_by(packages, |package| {
        countries::name_of(&package.country).map(str::to_owned)
    }))
}

fn group_by(packages: Vec<TourPackage>, name_of: impl Fn(&TourPackage) -> Option<String>) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();

    for package in packages {
        let Some(name) = name_of(&package) else { continue };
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

    places
}

/// The last part of a place's address, which is also how a post names it.
pub fn slug_of(name: &str) -> String {
    name.ascii().slug()
}

/// The address of a place's page.
pub fn path(slug: &str) -> String {
    format!("/places/{slug}")
}

pub fn country_path(slug: &str) -> String {
    format!("/countries/{slug}")
}

/// The country of a trip with a link to its page, for the site of a company that goes to several.
pub fn country_link(reach: TripReach, code: &str) -> Option<Value> {
    let name = countries::name_of(code).filter(|_| reach == TripReach::SeveralCountries)?;

    Some(json!({ "name": name, "in_words": countries::in_words(name), "href": country_path(&slug_of(name)) }))
}

/// Whether the menu has a link to the destinations. The same question as `to_choose_from`, for every page.
pub async fn is_choice(reach: TripReach) -> laravel::Result<bool> {
    if reach == TripReach::OneArea {
        return Ok(false);
    }

    let slugs = |names: Vec<String>| {
        let mut slugs: Vec<String> = names.iter().map(|name| slug_of(name)).collect();
        slugs.retain(|slug| !slug.is_empty());
        slugs.sort_unstable();
        slugs.dedup();
        slugs.len()
    };
    let places: Vec<String> = published()
        .filter(TourPackage::place.is_not_null())
        .pluck(TourPackage::place)
        .await?
        .into_iter()
        .flatten()
        .collect();

    if slugs(places) > 1 {
        return Ok(true);
    }

    Ok(reach == TripReach::SeveralCountries && slugs(published().pluck(TourPackage::country).await?) > 1)
}

/// Where to go, from the widest choice that the company has: countries, or else places. One alone is no choice, and a
/// company in one area shows its trips first.
pub async fn to_choose_from(reach: TripReach) -> laravel::Result<Vec<Value>> {
    if reach == TripReach::SeveralCountries {
        let countries = all_countries().await?;

        if countries.len() > 1 {
            return countries_in_list(&countries).await;
        }
    }

    let places = if reach == TripReach::OneArea {
        Vec::new()
    } else {
        all().await?
    };

    if places.len() < 2 {
        return Ok(Vec::new());
    }

    in_list(&places).await
}

pub async fn in_list(places: &[Place]) -> laravel::Result<Vec<Value>> {
    listed(places, path).await
}

pub async fn countries_in_list(countries: &[Place]) -> laravel::Result<Vec<Value>> {
    listed(countries, country_path).await
}

async fn listed(places: &[Place], path: fn(&str) -> String) -> laravel::Result<Vec<Value>> {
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
                "href": path(&place.slug),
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
    let country = country_link(company.reach(), &place.packages[0].country);

    if country.is_some() {
        // The other places of the same country, which is what someone reads about...
        places.retain(|other| {
            other
                .packages
                .iter()
                .any(|package| package.country == place.packages[0].country)
        });
    }

    render(Destination {
        path: path(&place.slug),
        is_country: false,
        text: text.map(|text| text.body),
        posts: posts::about(&place.slug).await?,
        country,
        inside: Vec::new(),
        others: in_list(&places).await?,
        place,
    })
    .await
}

/// What the page of a place or a country shows beside its trips.
pub struct Destination {
    pub place: Place,
    pub path: String,
    pub is_country: bool,
    pub text: Option<String>,
    pub posts: Vec<Value>,
    /// The country of a place, when the company goes to several.
    pub country: Option<Value>,
    /// The places of a country.
    pub inside: Vec<Value>,
    pub others: Vec<Value>,
}

impl Destination {
    /// Its name inside a sentence.
    fn in_words(&self) -> String {
        match self.is_country {
            true => countries::in_words(&self.place.name),
            false => self.place.name.clone(),
        }
    }
}

pub async fn render(destination: Destination) -> laravel::Result<Page> {
    let place = &destination.place;
    let company = tenancy::company().await?;
    let ids: Vec<u64> = place.packages.iter().map(|package| package.id).collect();
    let tours = tours::at(&place.packages).await?;
    let by_package = photos_of(ids.iter().copied()).await?;
    let photos = more_photos(by_package.values());
    let ratings = reviews::ratings().await?;
    let score = reviews::score(&reviews::sum(ids.iter().filter_map(|id| ratings.get(id))))?;

    head::merge(about_place(
        &tenancy::company_url(&company.slug),
        &company.name,
        &destination,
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

    // The first page shows the same trips by date and number of guests...
    let filter = match destination.is_country {
        true => json!({ "country": place.packages[0].country }),
        false => json!({ "place": place.name }),
    };

    Ok(inertia::render(
        "public/Place",
        props! {
            "place" => json!({ "name": place.name, "in_words": destination.in_words(), "slug": place.slug }),
            "country" => destination.country,
            "filter" => filter,
            "text" => destination.text,
            "tours" => tours,
            "photos" => photos,
            "score" => score,
            "reviews" => public::reviews::newest(Some(&ids)).await?,
            "posts" => destination.posts,
            "inside" => destination.inside,
            "others" => destination.others,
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
fn about_place(site: &str, company: &str, destination: &Destination, photo: Option<&PackagePhoto>) -> Head {
    let place = &destination.place;
    let titles: Vec<&str> = place.packages.iter().map(|package| package.title.as_str()).collect();
    let mut trail = Breadcrumbs::new().item("Trips", format!("{site}/"));

    if let Some(country) = &destination.country
        && let (Some(name), Some(href)) = (country["name"].as_str(), country["href"].as_str())
    {
        trail = trail.item(name, format!("{site}{href}"));
    }

    let mut head = Head::new()
        .title(format!("Trips in {}", destination.in_words()))
        .description(format!(
            "Go to {} with {company}: {}. See the dates, prices and seats left.",
            destination.in_words(),
            titles.join(", ")
        ))
        .canonical()
        .og_type(OgType::Website)
        .schema(trail.item(&place.name, format!("{site}{}", destination.path)));

    if let Some(photo) = photo
        && let Some(file) = pictures::files(&photo.name, photo.width).pop()
    {
        head = head.og_image(OgImage::new(format!("{site}/pictures/{file}")).alt(&photo.description));
    }

    head
}
