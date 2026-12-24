use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::handlers::guest_lists::coming;
use crate::models::{Booking, Departure, PickupPlace, TourPackage};

/// Where guests wait and when, on the clock of the trip.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pickup {
    pub place: String,
    /// Nothing when the package doesn't offer the place any more, so only the office knows.
    pub day: Option<Date>,
    pub time: Option<String>,
}

/// The places to choose from on this date, the earliest first. Needs the package.
pub fn offered(departure: &Departure) -> laravel::Result<Vec<Pickup>> {
    offered_at(&departure.tour_package, departure.leaves_at()?)
}

/// The same for a trip that leaves at this moment.
pub fn offered_at(package: &TourPackage, leaves: Timestamp) -> laravel::Result<Vec<Pickup>> {
    let mut places = package.pickup_places.to_vec();
    places.sort_by_key(|place| -place.minutes_before);

    places
        .iter()
        .map(|place| at(leaves, &package.time_zone, place))
        .collect()
}

/// Where and when this departure picks up the guests of a booking, if it does. Needs the package.
pub fn of(booking: &Booking, departure: &Departure) -> laravel::Result<Option<Pickup>> {
    // A ride comes to its guests...
    if departure.is_ride() {
        let address = booking.pickup_address.as_deref().cloned();

        return Ok(address
            .or_else(|| departure.tour_package.meeting_point.clone())
            .map(|place| Pickup {
                place,
                day: Some(departure.departs_on),
                time: Some(departure.departure_time.clone()),
            }));
    }

    let Some(name) = &booking.pickup_place else {
        return Ok(None);
    };

    Ok(Some(
        match departure
            .tour_package
            .pickup_places
            .iter()
            .find(|place| place.name == *name)
        {
            Some(place) => at(departure.leaves_at()?, &departure.time_zone, place)?,
            None => Pickup {
                place: name.clone(),
                day: None,
                time: None,
            },
        },
    ))
}

/// Where a ride ends for the guests of a booking, and the flight they come with, if it is a ride.
pub fn ride_of(booking: &Booking, departure: &Departure) -> Option<Value> {
    departure.is_ride().then(|| {
        json!({
            "pickup_address": booking.pickup_address.as_deref(),
            "dropoff_address": booking.dropoff_address.as_deref(),
            "flight_number": booking.flight_number.as_deref(),
        })
    })
}

fn at(leaves: Timestamp, time_zone: &str, place: &PickupPlace) -> laravel::Result<Pickup> {
    let waits = (leaves - i64::from(place.minutes_before).minutes()).in_tz(time_zone)?;

    Ok(Pickup {
        place: place.name.clone(),
        day: Some(waits.date()),
        time: Some(waits.strftime("%H:%M").to_string()),
    })
}

/// Refuse a place that the package doesn't offer, unless the booking has it already.
pub fn refuse_unknown(package: &TourPackage, name: Option<&str>, current: Option<&str>) -> laravel::Result<()> {
    if let Some(name) = name
        && Some(name) != current
        && !package.pickup_places.iter().any(|place| place.name == name)
    {
        invalid!(pickup_place => format!("{name} isn't offered any more. Choose another place."));
    }

    Ok(())
}

/// Who waits where, in the order of the drive, and how many come to the meeting point themselves. `held` counts guests
/// who aren't confirmed too. Nothing when the trip picks nobody up. Needs the package and the guests.
pub fn list(departure: &Departure, bookings: &[Booking], held: bool) -> laravel::Result<Option<Value>> {
    let mut stops: Vec<(Pickup, Vec<Value>, usize)> = Vec::new();
    let mut coming_alone = 0;

    for booking in bookings {
        let guests: Vec<_> = coming(booking, held).collect();

        let Some(first) = guests.first() else {
            continue;
        };
        let Some(pickup) = of(booking, departure)? else {
            coming_alone += guests.len();
            continue;
        };
        let party = json!({
            "reference": booking.reference,
            "name": first.name(),
            "guests": guests.len(),
            "contact_number": guests.iter().find_map(|guest| guest.contact_number.as_ref()),
        });

        match stops.iter_mut().find(|(stop, ..)| *stop == pickup) {
            Some((_, parties, count)) => {
                parties.push(party);
                *count += guests.len();
            }
            None => stops.push((pickup, vec![party], guests.len())),
        }
    }

    if stops.is_empty() {
        return Ok(None);
    }

    // A place without a time comes first, because someone has to agree on one...
    stops.sort_by(|(one, ..), (other, ..)| {
        (one.day, &one.time, &one.place).cmp(&(other.day, &other.time, &other.place))
    });
    let stops: Vec<Value> = stops
        .into_iter()
        .map(|(pickup, parties, guests)| json!({ "pickup": pickup, "parties": parties, "guests": guests }))
        .collect();

    Ok(Some(json!({ "stops": stops, "coming_alone": coming_alone })))
}
