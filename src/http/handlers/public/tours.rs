use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::head::schema::{self, Breadcrumbs, Offer, Product, Thing};
use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::online_bookings::MAX_GUESTS;
use crate::actions::reviews::Score;
use crate::actions::visits::{self, Step};
use crate::actions::{reviews, seats};
use crate::http::handlers::packages::distinct;
use crate::http::handlers::public::{self, boats, places, posts};
use crate::models::{
    Company, Departure, DepartureStatus, PackagePhoto, PackageStatus, TourPackage, TripReach, rates_of,
};
use crate::{countries, philippine_time, pictures, tenancy};

/// How many of a tour's next dates a list shows.
const DATES_IN_LIST: usize = 4;
/// How many kinds of trips the first page shows with a photo.
const KINDS_WITH_PHOTOS: usize = 8;
/// How many other trips a trip's page shows.
const OTHER_TRIPS: usize = 3;
/// How many of the company's answers a trip's page shows.
const QUESTIONS_ON_TRIP: usize = 5;

#[laravel::query]
pub struct TourFilters {
    /// Leaving on this day or later.
    date: Option<Date>,
    guests: Option<i64>,
    /// Two letters. Only a company that goes to several countries has this choice.
    country: Option<String>,
    place: Option<String>,
    kind: Option<String>,
    length: Option<Length>,
}

/// How long a trip takes, in groups that people choose from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Length {
    Day,
    Few,
    Long,
}

impl Length {
    fn of(package: &TourPackage) -> Self {
        match package.itinerary.len() {
            0 | 1 => Self::Day,
            2 | 3 => Self::Few,
            _ => Self::Long,
        }
    }
}

impl TourFilters {
    fn matches(&self, package: &TourPackage) -> bool {
        let has = |labels: &[String], wanted: &str| {
            labels
                .iter()
                .any(|label| label.to_lowercase() == wanted.trim().to_lowercase())
        };

        self.country.as_deref().is_none_or(|country| country == package.country)
            && self
                .place
                .as_deref()
                .is_none_or(|place| has(package.place.as_slice(), place))
            && self.kind.as_deref().is_none_or(|kind| has(&package.kinds, kind))
            && self.length.is_none_or(|length| length == Length::of(package))
    }
}

/// Whether customers can book a date, and why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Open,
    Full,
    /// The booking cutoff has passed.
    Closed,
    /// Guests can book from a later day.
    NotYet,
    /// Its guests are asked to move to another date.
    Paused,
    Cancelled,
}

/// Needs the package. `left` is what `seats::taken` leaves of the capacity, the same number that staff see.
pub fn availability(departure: &Departure, left: i64) -> laravel::Result<Availability> {
    Ok(if departure.status == DepartureStatus::Cancelled {
        Availability::Cancelled
    } else if departure.is_moving {
        Availability::Paused
    } else if departure.booking_cutoff()? <= laravel::now().timestamp() {
        Availability::Closed
    } else if departure.opens_on()?.is_some() {
        Availability::NotYet
    } else if left <= 0 {
        Availability::Full
    } else {
        Availability::Open
    })
}

pub async fn index(Query(mut filters): Query<TourFilters>) -> laravel::Result<Page> {
    let today = philippine_time::today()?;
    let company = tenancy::company().await?;
    let reach = company.reach();
    filters.country = filters.country.take().filter(|_| reach == TripReach::SeveralCountries);
    let guests = filters.guests.filter(|guests| (1..=1000).contains(guests)).unwrap_or(1);
    let from = filters.date.unwrap_or(today).max(today);
    // The chosen day stands in the middle of its week, as long as no day is over...
    let first_day = (from - 3.days()).max(today);
    let departures = upcoming(first_day).await?;
    let left = seats_left(&departures).await?;
    let mut tours = open_tours(&departures, &left, from, guests)?;
    let packages = packages_of(&departures);
    // Only what these dates offer can be chosen, before the choice itself takes any away...
    let offered = || tours.iter().map(|(id, _)| packages[id]);
    // A country narrows the places down, and choosing another one starts again...
    let mut places = distinct(
        offered()
            .filter(|package| {
                filters
                    .country
                    .as_ref()
                    .is_none_or(|country| *country == package.country)
            })
            .filter_map(|package| package.place.clone()),
    );
    let mut countries: Vec<(&str, &str)> = match reach {
        TripReach::SeveralCountries => offered()
            .filter_map(|package| Some((countries::name_of(&package.country)?, package.country.as_str())))
            .collect(),
        _ => Vec::new(),
    };
    countries.sort_unstable();
    countries.dedup();
    let mut kinds = distinct(offered().flat_map(|package| package.kinds.iter().cloned()));
    let mut lengths: Vec<Length> = offered().map(Length::of).collect();
    places.sort();
    kinds.sort();
    lengths.sort();
    lengths.dedup();
    let photos = photos_of(tours.iter().map(|(id, _)| *id)).await?;
    let pictured = kinds_with_photos(&kinds, &offered().collect::<Vec<_>>(), &photos);
    let choices = json!({ "countries": countries, "places": places, "kinds": kinds, "lengths": lengths });
    tours.retain(|(id, _)| filters.matches(packages[id]));

    // Someone who chose a day wants to travel then...
    let planned = match filters.date {
        Some(_) => Vec::new(),
        None => planned(&filters, &departures, &left, &tours).await?,
    };
    let next_day = departures
        .iter()
        .find(|departure| tours.first().is_some_and(|(_, dates)| dates[0]["id"] == departure.id))
        .map(|departure| departure.departs_on);
    // The photo that fills the top of the page...
    let top = match &company.headline_photo {
        Some(photo) => Some((&photo.name, photo.width)),
        None => tours
            .iter()
            .find_map(|(id, _)| photos.get(id)?.first())
            .map(|photo| (&photo.name, photo.width)),
    };

    if let Some((name, width)) = top {
        head::merge(Head::new().link(pictures::preload(name, width, "(min-width: 1024px) 100vw, 130vw")));
    }

    let ratings = reviews::ratings().await?;
    let tours = cards(reach, tours, &packages, &photos, &ratings, &HashMap::new())?;
    let of_choice: Vec<&Departure> = departures
        .iter()
        .filter(|departure| filters.matches(&departure.tour_package))
        .collect();
    // Until someone chooses a day, the week starts with the first one that has a trip...
    let first_day = match filters.date {
        Some(_) => Some(first_day),
        None => next_day,
    };
    let week = match first_day {
        Some(first) => (0..7_i64)
            .map(|day| day_of_week(first + day.days(), &of_choice, &left, guests))
            .collect::<laravel::Result<Vec<Value>>>()?,
        None => Vec::new(),
    };

    head::merge(about_company(&company));

    Ok(inertia::render(
        "public/Tours",
        props! {
            "first_page" => company.first_page(),
            "tours" => tours,
            "planned" => planned,
            "week" => week,
            "places" => places::to_choose_from(reach).await?,
            "posts" => posts::newest(None).await?,
            "reviews" => public::reviews::newest(None).await?,
            "score" => reviews::score(&reviews::sum(ratings.values()))?,
            "choices" => choices,
            "kinds" => pictured,
            "filters" => json!({
                "date": filters.date.filter(|date| *date >= today),
                "guests": guests,
                "country": filters.country,
                "place": filters.place,
                "kind": filters.kind,
                "length": filters.length,
            }),
            "today" => today,
            "can_book" => company.takes_online_bookings,
        },
    ))
}

/// The kinds that most of these trips have, each with a photo. One kind alone is no choice, so then there are none.
fn kinds_with_photos(
    kinds: &[String],
    packages: &[&TourPackage],
    photos: &BTreeMap<u64, Vec<PackagePhoto>>,
) -> Vec<Value> {
    if kinds.len() < 2 {
        return Vec::new();
    }

    let mut kinds: Vec<(&String, Vec<&TourPackage>)> = kinds
        .iter()
        .map(|kind| {
            let of_kind = packages.iter().copied().filter(|package| package.kinds.contains(kind));

            (kind, of_kind.collect())
        })
        .collect();
    kinds.sort_by_key(|(_, packages)| Reverse(packages.len()));
    kinds.truncate(KINDS_WITH_PHOTOS);
    let mut shown = HashSet::new();

    kinds
        .into_iter()
        .map(|(kind, packages)| {
            let of_kind = || packages.iter().filter_map(|package| photos.get(&package.id));
            // The main photos are on the cards above, and the second ones often stand for places...
            let candidates = || {
                of_kind()
                    .flat_map(|photos| photos.iter().skip(2))
                    .chain(of_kind().filter_map(|photos| photos.get(1)))
                    .chain(of_kind().filter_map(|photos| photos.first()))
            };
            let photo = candidates()
                .find(|photo| !shown.contains(&photo.id))
                .or_else(|| candidates().next());
            shown.extend(photo.map(|photo| photo.id));

            json!({ "name": kind, "trips": packages.len(), "photo": photo })
        })
        .collect()
}

/// The trips that someone can book from today, as the first page shows them before anyone chooses anything.
pub async fn bookable() -> laravel::Result<Vec<Value>> {
    let today = philippine_time::today()?;
    let departures = upcoming(today).await?;
    let left = seats_left(&departures).await?;
    let tours = open_tours(&departures, &left, today, 1)?;
    let photos = photos_of(tours.iter().map(|(id, _)| *id)).await?;

    let reach = tenancy::company().await?.reach();

    cards(
        reach,
        tours,
        &packages_of(&departures),
        &photos,
        &reviews::ratings().await?,
        &HashMap::new(),
    )
}

/// These published trips, with the ones that someone can book now first.
pub async fn at(packages: &[TourPackage]) -> laravel::Result<Vec<Value>> {
    let today = philippine_time::today()?;
    let departures = upcoming(today).await?;
    let left = seats_left(&departures).await?;
    let by_id: HashMap<u64, &TourPackage> = packages.iter().map(|package| (package.id, package)).collect();
    let mut tours = open_tours(&departures, &left, today, 1)?;
    tours.retain(|(id, _)| by_id.contains_key(id));

    for package in packages {
        if !tours.iter().any(|(id, _)| *id == package.id) {
            tours.push((package.id, Vec::new()));
        }
    }

    let photos = photos_of(by_id.keys().copied()).await?;

    let reach = tenancy::company().await?.reach();

    cards(
        reach,
        tours,
        &by_id,
        &photos,
        &reviews::ratings().await?,
        &openings(&departures, &left)?,
    )
}

pub async fn show(Params(slug): Params<String>, request: Request) -> laravel::Result<Page> {
    let package = TourPackage::query()
        .filter(
            TourPackage::slug.eq(&slug)
                & TourPackage::status.is_in([PackageStatus::Published, PackageStatus::Archived]),
        )
        .first()
        .await?
        .or_abort(404)?;
    let is_offered = package.status == PackageStatus::Published;
    let company = tenancy::company().await?;
    let today = philippine_time::today()?;
    let all = upcoming(today).await?;
    let left = seats_left(&all).await?;
    let departures: Vec<&Departure> = all
        .iter()
        .filter(|departure| departure.tour_package_id == package.id)
        .collect();
    let dates = departures
        .iter()
        .map(|departure| {
            let mut date = date(departure, left[&departure.id])?;
            date["rates"] = json!(departure.rates());

            Ok(date)
        })
        .collect::<laravel::Result<Vec<Value>>>()?;

    visits::count(&request, package.id, Step::Opened).await?;

    let mut others = open_tours(&all, &left, today, 1)?;
    others.retain(|(id, _)| *id != package.id);
    let packages = packages_of(&all);
    // Those of the same place first, and otherwise the one that leaves first...
    others.sort_by_key(|(id, _)| package.place.is_none() || packages[id].place != package.place);
    others.truncate(OTHER_TRIPS);

    let mut photos = photos_of(others.iter().map(|(id, _)| *id).chain([package.id])).await?;
    let ratings = reviews::ratings().await?;
    let others = cards(company.reach(), others, &packages, &photos, &ratings, &HashMap::new())?;
    let photos = photos.remove(&package.id).unwrap_or_default();
    let mut open_prices = Vec::new();

    for departure in &departures {
        if availability(departure, left[&departure.id])? == Availability::Open {
            open_prices.push(departure.price_centavos());
        }
    }

    let lowest = open_prices.iter().min().copied();
    let score = match ratings.get(&package.id) {
        Some(ratings) => reviews::score(ratings)?,
        None => None,
    };
    head::merge(about_tour(&company, &package, photos.first(), lowest, score));

    if let Some(photo) = photos.first() {
        let sizes = match photos.len() {
            1 => "92vw",
            _ => "(min-width: 768px) 62vw, 80vw",
        };
        head::merge(Head::new().link(pictures::preload(&photo.name, photo.width, sizes)));
    }

    Ok(inertia::render(
        "public/Tour",
        props! {
            "is_offered" => is_offered,
            "dates" => dates,
            "others" => others,
            "questions" => company.questions.iter().take(QUESTIONS_ON_TRIP).collect::<Vec<_>>(),
            "has_more_questions" => company.questions.len() > QUESTIONS_ON_TRIP,
            "photos" => photos,
            "score" => score,
            "reviews" => public::reviews::newest(Some(&[package.id])).await?,
            "can_book" => company.takes_online_bookings,
            "max_guests" => MAX_GUESTS,
            "terms" => terms(&company, &package),
            "boats" => boats::for_trip(&company, &package).await?,
            "tour" => json!({
                "slug": package.slug,
                "url": format!("{}{}", tenancy::company_url(&company.slug), path(&package)),
                "title": package.title,
                "summary": package.summary,
                "place": package.place,
                "country": places::country_link(company.reach(), &package.country),
                "country_code": package.country,
                "time_zone": package.time_zone,
                "place_slug": package.place.as_deref().map(places::slug_of).filter(|slug| !slug.is_empty()),
                "activity_level": package.activity_level,
                "highlights": package.highlights,
                "good_for": package.good_for,
                "not_for": package.not_for,
                "videos": package.players(),
                "itinerary": package.itinerary,
                "inclusions": package.inclusions,
                "exclusions": package.exclusions,
                "meeting_point": package.meeting_point,
                "pickup_places": package.pickup_places.iter().map(|place| &place.name).collect::<Vec<_>>(),
                "check_in_info": package.check_in_info,
                "arrival_time": package.arrival_time,
                "expected_when": package.expected_when,
                "min_pax": package.min_pax,
                "rates": rates_of(&package),
                "extras": package.extras,
                "local_fees": package.local_fees,
            }),
        },
    ))
}

/// What guests of this trip accept before they book.
pub fn terms(company: &Company, package: &TourPackage) -> Value {
    json!({
        "booking_terms": company.booking_terms,
        "waiver": company.waiver.as_ref().filter(|_| package.needs_waiver),
        "cancellation_policy": company.cancellation_policy,
        "cancellation_fees": package.cancellation_fees.as_ref().unwrap_or(&company.cancellation_fees),
        "non_refundable_centavos": package.non_refundable_centavos,
    })
}

/// The address of a tour's page.
pub fn path(package: &TourPackage) -> String {
    format!("/tours/{}", package.slug)
}

/// What search engines and shared links say about the company.
fn about_company(company: &Company) -> Head {
    let site = tenancy::company_url(&company.slug);
    let mut agency = Thing::new("TravelAgency")
        .set("name", &company.name)
        .set("url", format!("{site}/"));

    for (property, value) in [
        ("telephone", &company.contact_phone),
        ("email", &company.contact_email),
        ("address", &company.address),
    ] {
        if let Some(value) = value {
            agency = agency.set(property, value);
        }
    }

    if let Some(logo) = &company.logo {
        agency = agency.set("logo", format!("{site}/pictures/{logo}"));
    }

    let mut head = Head::new();

    // What shows when someone sends the site to a friend...
    if let Some(photo) = &company.headline_photo
        && let Some(file) = photo.files().pop()
    {
        head = head.og_image(OgImage::new(format!("{site}/pictures/{file}")).alt(&photo.description));
    }

    head.title("Trips you can book")
        .description(format!(
            "See the dates, prices and seats left on {} trips{}.",
            company.name,
            match company.reach() {
                TripReach::SeveralCountries => "",
                _ => " in the Philippines",
            }
        ))
        .canonical()
        .og_type(OgType::Website)
        .schema(agency)
}

/// `lowest` is the lowest price of a date that takes bookings, if there is one.
fn about_tour(
    company: &Company,
    package: &TourPackage,
    photo: Option<&PackagePhoto>,
    lowest: Option<i64>,
    score: Option<Score>,
) -> Head {
    let site = tenancy::company_url(&company.slug);
    let page = format!("{site}{}", path(package));
    let mut head = Head::new()
        .title(package.seo_title.as_ref().unwrap_or(&package.title))
        .canonical()
        .og_type(OgType::Website);
    // Old links still work, but nobody should find a trip that isn't offered any more...
    if package.status != PackageStatus::Published {
        return head.hidden_from_robots();
    }

    let price = lowest.unwrap_or(package.base_price_centavos);
    let mut product = Product::new().name(&package.title).offers(
        Offer::new()
            .price(format!("{}.{:02}", price / 100, price % 100))
            .currency("PHP")
            .url(&page)
            .availability(if lowest.is_some() {
                schema::Availability::InStock
            } else {
                schema::Availability::SoldOut
            }),
    );

    if let Some(text) = package.seo_description.as_ref().or(package.summary.as_ref()) {
        head = head.description(text);
        product = product.description(text);
    }

    if let Some(score) = score {
        product = product.set(
            "aggregateRating",
            Thing::new("AggregateRating")
                .set("ratingValue", score.average)
                .set("reviewCount", score.count),
        );
    }

    if let Some(photo) = photo
        && let Some(file) = pictures::files(&photo.name, photo.width).pop()
    {
        let address = format!("{site}/pictures/{file}");
        head = head.og_image(OgImage::new(&address).alt(&photo.description));
        product = product.image(address);
    }

    let mut trail = Breadcrumbs::new().item("Trips", format!("{site}/"));

    if let Some(country) = places::country_link(company.reach(), &package.country)
        && let (Some(name), Some(href)) = (country["name"].as_str(), country["href"].as_str())
    {
        trail = trail.item(name, format!("{site}{href}"));
    }

    if let Some(place) = &package.place
        && let slug = places::slug_of(place)
        && !slug.is_empty()
    {
        trail = trail.item(place, format!("{site}{}", places::path(&slug)));
    }

    head.schema(product).schema(trail.item(&package.title, page))
}

/// A departure as customers see it. Needs the package.
pub fn date(departure: &Departure, left: i64) -> laravel::Result<Value> {
    Ok(json!({
        "id": departure.id,
        "departs_on": departure.departs_on,
        "last_day": departure.last_day(),
        "departure_time": departure.departure_time,
        "time_zone": departure.time_zone,
        "price_centavos": departure.price_centavos(),
        "seats_left": left.max(0),
        "availability": availability(departure, left)?,
        "opens_on": departure.opens_on()?,
    }))
}

/// The dates of published packages within a year, in order. Cancelled ones are included, so nobody wonders where a
/// date went.
async fn upcoming(from: Date) -> laravel::Result<Vec<Departure>> {
    let query = Departure::query()
        .with(Departure::tour_package)
        .has_where(
            Departure::tour_package,
            TourPackage::status.eq(PackageStatus::Published),
        )
        .filter(
            Departure::departs_on.between(from, from + 1.year())
                & Departure::is_private.eq(false)
                & Departure::status.is_in([
                    DepartureStatus::Scheduled,
                    DepartureStatus::Confirmed,
                    DepartureStatus::Cancelled,
                ]),
        );

    let mut departures = query
        .order_by(Departure::departs_on.asc())
        .order_by(Departure::departure_time.asc())
        .order_by(Departure::id.asc())
        .get()
        .await?;
    let mut has_left = Vec::new();

    for departure in &departures {
        has_left.push(departure.has_left()?);
    }

    let mut has_left = has_left.into_iter();
    departures.retain(|_| !has_left.next().unwrap_or_default());

    Ok(departures)
}

/// The dates that take bookings for this many guests, by package. They come in order of date, so the tour that leaves
/// first is listed first.
fn open_tours(
    departures: &[Departure],
    left: &HashMap<u64, i64>,
    from: Date,
    guests: i64,
) -> laravel::Result<Vec<(u64, Vec<Value>)>> {
    let mut tours: Vec<(u64, Vec<Value>)> = Vec::new();

    for departure in departures.iter().filter(|departure| departure.departs_on >= from) {
        let left = left[&departure.id];

        if availability(departure, left)? != Availability::Open || left < guests {
            continue;
        }

        let date = json!({
            "id": departure.id,
            "departs_on": departure.departs_on,
            "departure_time": departure.departure_time,
            "time_zone": departure.time_zone,
            "seats_left": left,
            "price_centavos": departure.price_centavos(),
        });

        match tours.iter_mut().find(|(id, _)| *id == departure.tour_package_id) {
            Some((_, dates)) => dates.push(date),
            None => tours.push((departure.tour_package_id, vec![date])),
        }
    }

    Ok(tours)
}

/// When booking opens for each package whose dates nobody can book yet.
fn openings(departures: &[Departure], left: &HashMap<u64, i64>) -> laravel::Result<HashMap<u64, Date>> {
    let mut openings = HashMap::new();

    for departure in departures {
        if let Some(day) = departure.opens_on()?
            && availability(departure, left[&departure.id])? == Availability::NotYet
        {
            // They come in order of date, and so do the days on which they open...
            openings.entry(departure.tour_package_id).or_insert(day);
        }
    }

    Ok(openings)
}

/// Trips that will run and that nobody can book yet: those that open soon first, then those without a date.
async fn planned(
    filters: &TourFilters,
    departures: &[Departure],
    left: &HashMap<u64, i64>,
    open: &[(u64, Vec<Value>)],
) -> laravel::Result<Vec<Value>> {
    let opening = openings(departures, left)?;
    let mut packages = TourPackage::query()
        .filter(
            TourPackage::status.eq(PackageStatus::Published)
                & (TourPackage::expected_when.is_not_null() | TourPackage::id.is_in(opening.keys().copied())),
        )
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .get()
        .await?;
    packages.retain(|package| !open.iter().any(|(id, _)| *id == package.id) && filters.matches(package));
    packages.sort_by_key(|package| opening.get(&package.id).copied().unwrap_or(Date::MAX));
    let tours = packages.iter().map(|package| (package.id, Vec::new())).collect();
    let photos = photos_of(packages.iter().map(|package| package.id)).await?;

    cards(
        tenancy::company().await?.reach(),
        tours,
        &packages.iter().map(|package| (package.id, package)).collect(),
        &photos,
        &reviews::ratings().await?,
        &opening,
    )
}

fn packages_of(departures: &[Departure]) -> HashMap<u64, &TourPackage> {
    departures
        .iter()
        .map(|departure| (departure.tour_package_id, &*departure.tour_package))
        .collect()
}

/// Trips as a list shows them, from what `open_tours` found.
fn cards(
    reach: TripReach,
    tours: Vec<(u64, Vec<Value>)>,
    packages: &HashMap<u64, &TourPackage>,
    photos: &BTreeMap<u64, Vec<PackagePhoto>>,
    ratings: &HashMap<u64, reviews::Ratings>,
    opening: &HashMap<u64, Date>,
) -> laravel::Result<Vec<Value>> {
    tours
        .into_iter()
        .map(|(id, dates)| {
            let package = packages[&id];
            let prices: Vec<i64> = dates
                .iter()
                .filter_map(|date| date["price_centavos"].as_i64())
                .collect();
            // The country comes after the place, or alone in a sentence...
            let country = countries::name_of(&package.country)
                .filter(|_| reach == TripReach::SeveralCountries)
                .map(|name| match package.place {
                    Some(_) => name.to_owned(),
                    None => countries::in_words(name),
                });
            let lowest = prices.iter().min().copied().unwrap_or(package.base_price_centavos);

            Ok(json!({
                "slug": package.slug,
                "title": package.title,
                "summary": package.summary,
                "score": ratings.get(&id).map(reviews::score).transpose()?.flatten(),
                "days": package.itinerary.len(),
                "activity_level": package.activity_level,
                "place": package.place,
                "country": country,
                "expected_when": package.expected_when,
                "opens_on": opening.get(&id),
                "price_centavos": lowest,
                "has_other_prices": prices.iter().any(|price| *price != lowest),
                "photo": photos.get(&id).and_then(|photos| photos.first()),
                "more_dates": dates.len().saturating_sub(DATES_IN_LIST),
                "dates": dates.into_iter().take(DATES_IN_LIST).collect::<Vec<_>>(),
            }))
        })
        .collect()
}

/// What one day offers a group: the lowest price, and the most seats that one trip still has.
fn day_of_week(day: Date, departures: &[&Departure], left: &HashMap<u64, i64>, guests: i64) -> laravel::Result<Value> {
    let mut open = Vec::new();
    let mut is_full = false;

    for departure in departures.iter().filter(|departure| departure.departs_on == day) {
        let left = left[&departure.id];

        match availability(departure, left)? {
            Availability::Open => open.push((departure.price_centavos(), left)),
            Availability::Full => is_full = true,
            _ => {}
        }
    }

    let most = open.iter().map(|(_, left)| *left).max();
    open.retain(|(_, left)| *left >= guests);

    Ok(json!({
        "day": day,
        "trips": open.len(),
        "price_centavos": open.iter().map(|(price, _)| *price).min(),
        // Seats of a trip that is too small for the group still say how many can come...
        "seats_left": most.unwrap_or_default(),
        "is_full": is_full && most.is_none(),
    }))
}

async fn seats_left(departures: &[Departure]) -> laravel::Result<HashMap<u64, i64>> {
    let ids: Vec<u64> = departures.iter().map(|departure| departure.id).collect();
    let taken = seats::taken(&ids).await?;

    Ok(departures
        .iter()
        .map(|departure| {
            let taken = taken.get(&departure.id).copied().unwrap_or_default();

            (departure.id, i64::from(departure.capacity) - taken.total())
        })
        .collect())
}

/// The photos of each of these packages, with the main one first.
pub async fn photos_of(
    package_ids: impl IntoIterator<Item = u64>,
) -> laravel::Result<BTreeMap<u64, Vec<PackagePhoto>>> {
    let photos = PackagePhoto::query()
        .filter(PackagePhoto::tour_package_id.is_in(package_ids))
        .order_by(PackagePhoto::position.asc())
        .order_by(PackagePhoto::id.asc())
        .get()
        .await?;
    let mut by_package: BTreeMap<u64, Vec<PackagePhoto>> = BTreeMap::new();

    for photo in photos {
        by_package.entry(photo.tour_package_id).or_default().push(photo);
    }

    Ok(by_package)
}
