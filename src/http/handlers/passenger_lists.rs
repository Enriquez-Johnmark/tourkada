use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::http::handlers::guest_lists::{bookings_on, coming};
use crate::models::{CheckInPolicy, Departure, Guest, Mark, User, VehicleKind};
use crate::tenancy;

/// Someone younger is a child on the list, with the adult they travel with.
const ADULT_AGE: i16 = 18;

/// Everyone on board, on the form that MARINA asks for (Memorandum Circular 180). It has no birthday, phone number or
/// anything else that the port doesn't ask for.
pub async fn show(Authenticated(user): Authenticated<User>, mut departure: Departure) -> laravel::Result<Page> {
    user.authorize(CheckInPolicy::list_passengers, &departure).await?;
    departure
        .load((Departure::tour_package, Departure::staff, Departure::vehicles))
        .await?;
    let mut passengers: Vec<Value> = Vec::new();

    for booking in &bookings_on(&departure).await? {
        let guests: Vec<&Guest> = coming(booking, false)
            .filter(|guest| guest.mark() != Some(Mark::NoShow))
            .collect();
        let adult = guests
            .iter()
            .find(|guest| age_of(guest, departure.departs_on).is_some_and(|age| age >= ADULT_AGE));

        for guest in &guests {
            let age = age_of(guest, departure.departs_on);

            passengers.push(json!({
                "id": guest.id,
                "name": guest.name(),
                "age": age,
                "companion": age
                    .filter(|age| *age < ADULT_AGE)
                    .and_then(|_| adult.and_then(|adult| adult.name())),
                "nationality": guest.nationality,
                "address": guest.address.as_deref(),
            }));
        }
    }

    let package = &departure.tour_package;

    Ok(inertia::render(
        "departures/Passengers",
        props! {
            "company" => tenancy::company().await?.name,
            "passengers" => passengers,
            "trip" => json!({
                "id": departure.id,
                "title": package.title,
                "departs_on": departure.departs_on,
                "departure_time": departure.departure_time,
                "time_zone": departure.time_zone,
                "meeting_point": package.meeting_point,
                "boats": departure
                    .vehicles
                    .iter()
                    .filter(|vehicle| vehicle.kind == VehicleKind::Boat)
                    .map(|vehicle| &vehicle.name)
                    .collect::<Vec<_>>(),
                "staff": departure.staff.iter().map(|person| &person.name).collect::<Vec<_>>(),
            }),
        },
    ))
}

/// In whole years on the day of the trip.
fn age_of(guest: &Guest, day: Date) -> Option<i16> {
    let born = guest.birthday.as_ref()?.0;
    let had_birthday = (day.month(), day.day()) >= (born.month(), born.day());

    Some(day.year() - born.year() - i16::from(!had_birthday))
}
