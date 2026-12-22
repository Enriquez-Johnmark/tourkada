use std::collections::{BTreeMap, HashMap};

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::online_bookings::MAX_GUESTS;
use crate::actions::seats;
use crate::models::{Departure, DepartureStatus, PackagePhoto, PackageStatus, TourPackage, rates_of};
use crate::{philippine_time, tenancy};

/// How many of a tour's next dates a list shows.
const DATES_IN_LIST: usize = 4;

#[laravel::query]
pub struct TourFilters {
    /// Leaving on this day or later.
    date: Option<Date>,
    guests: Option<i64>,
}

/// Whether customers can book a date, and why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Open,
    Full,
    /// The booking cutoff has passed.
    Closed,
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
    } else if left <= 0 {
        Availability::Full
    } else {
        Availability::Open
    })
}

pub async fn index(Query(filters): Query<TourFilters>) -> laravel::Result<Page> {
    let today = philippine_time::today()?;
    let guests = filters.guests.filter(|guests| (1..=1000).contains(guests)).unwrap_or(1);
    let from = filters.date.unwrap_or(today).max(today);
    let departures = upcoming(from, None).await?;
    let left = seats_left(&departures).await?;
    let mut tours: Vec<(u64, Vec<Value>)> = Vec::new();

    // They come in order of date, so the tour that leaves first is listed first...
    for departure in &departures {
        let left = left[&departure.id];

        if availability(departure, left)? != Availability::Open || left < guests {
            continue;
        }

        let date = json!({
            "id": departure.id,
            "departs_on": departure.departs_on,
            "departure_time": departure.departure_time,
            "seats_left": left,
        });

        match tours.iter_mut().find(|(id, _)| *id == departure.tour_package_id) {
            Some((_, dates)) => dates.push(date),
            None => tours.push((departure.tour_package_id, vec![date])),
        }
    }

    let packages: HashMap<u64, &TourPackage> = departures
        .iter()
        .map(|departure| (departure.tour_package_id, &*departure.tour_package))
        .collect();
    let photos = photos_of(tours.iter().map(|(id, _)| *id)).await?;
    let tours: Vec<Value> = tours
        .into_iter()
        .map(|(id, dates)| {
            let package = packages[&id];

            json!({
                "slug": package.slug,
                "title": package.title,
                "summary": package.summary,
                "days": package.itinerary.len(),
                "price_centavos": package.base_price_centavos,
                "photo": photos.get(&id).and_then(|photos| photos.first()),
                "more_dates": dates.len().saturating_sub(DATES_IN_LIST),
                "dates": dates.into_iter().take(DATES_IN_LIST).collect::<Vec<_>>(),
            })
        })
        .collect();

    Ok(inertia::render(
        "public/Tours",
        props! {
            "tours" => tours,
            "filters" => json!({ "date": filters.date.filter(|date| *date >= today), "guests": guests }),
            "today" => today,
            "can_book" => tenancy::company().await?.takes_online_bookings,
        },
    ))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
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
    let departures = if is_offered {
        upcoming(philippine_time::today()?, Some(package.id)).await?
    } else {
        Vec::new()
    };
    let left = seats_left(&departures).await?;
    let dates = departures
        .iter()
        .map(|departure| date(departure, left[&departure.id]))
        .collect::<laravel::Result<Vec<Value>>>()?;

    Ok(inertia::render(
        "public/Tour",
        props! {
            "is_offered" => is_offered,
            "dates" => dates,
            "photos" => photos_of([package.id]).await?.remove(&package.id).unwrap_or_default(),
            "can_book" => company.takes_online_bookings,
            "max_guests" => MAX_GUESTS,
            "terms" => json!({
                "booking_terms": company.booking_terms,
                "cancellation_policy": company.cancellation_policy,
                "cancellation_fees": package.cancellation_fees.as_ref().unwrap_or(&company.cancellation_fees),
                "non_refundable_centavos": package.non_refundable_centavos,
            }),
            "tour" => json!({
                "slug": package.slug,
                "title": package.title,
                "summary": package.summary,
                "itinerary": package.itinerary,
                "inclusions": package.inclusions,
                "exclusions": package.exclusions,
                "meeting_point": package.meeting_point,
                "check_in_info": package.check_in_info,
                "arrival_time": package.arrival_time,
                "min_pax": package.min_pax,
                "rates": rates_of(&package),
            }),
        },
    ))
}

/// A departure as customers see it. Needs the package.
pub fn date(departure: &Departure, left: i64) -> laravel::Result<Value> {
    Ok(json!({
        "id": departure.id,
        "departs_on": departure.departs_on,
        "last_day": departure.last_day(),
        "departure_time": departure.departure_time,
        "seats_left": left.max(0),
        "availability": availability(departure, left)?,
    }))
}

/// The dates of published packages within a year, in order. Cancelled ones are included, so nobody wonders where a
/// date went.
async fn upcoming(from: Date, package_id: Option<u64>) -> laravel::Result<Vec<Departure>> {
    let mut query = Departure::query()
        .with(Departure::tour_package)
        .has_where(
            Departure::tour_package,
            TourPackage::status.eq(PackageStatus::Published),
        )
        .filter(
            Departure::departs_on.between(from, from + 1.year())
                & Departure::status.is_in([
                    DepartureStatus::Scheduled,
                    DepartureStatus::Confirmed,
                    DepartureStatus::Cancelled,
                ]),
        );

    if let Some(id) = package_id {
        query = query.filter(Departure::tour_package_id.eq(id));
    }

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
async fn photos_of(package_ids: impl IntoIterator<Item = u64>) -> laravel::Result<BTreeMap<u64, Vec<PackagePhoto>>> {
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
