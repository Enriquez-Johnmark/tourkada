use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::boats;
use crate::http::handlers::vehicle_offers;
use crate::models::{BoatClosure, BoatTrip, Vehicle};
use crate::philippine_time;

/// When a boat or van is busy, and where the office closes days or books a boat for someone who calls.
pub async fn show(mut vehicle: Vehicle) -> laravel::Result<Page> {
    vehicle_offers::refuse_unrented(&vehicle).await?;
    vehicle.load(Vehicle::boat_trips.with(BoatTrip::tour_package)).await?;
    let today = philippine_time::today()?;
    let trips = if vehicle.is_offered && vehicle.retired_at.is_none() {
        boats::trips_on_offer(&vehicle)
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "vehicles/Days",
        props! {
            "today" => today,
            "busy" => boats::upcoming(vehicle.id).await?
                .iter()
                .map(|(departure, guests)| json!({
                    "id": departure.id,
                    "title": departure.tour_package.title,
                    "departs_on": departure.departs_on,
                    "last_day": departure.last_day(),
                    "departure_time": departure.departure_time,
                    "time_zone": departure.time_zone,
                    "is_ride": departure.is_ride(),
                    "is_whole": departure.boat_id.is_some(),
                    "guests": guests,
                }))
                .collect::<Vec<Value>>(),
            "closures" => BoatClosure::query()
                .filter(BoatClosure::vehicle_id.eq(vehicle.id) & BoatClosure::ends_on.ge(today))
                .order_by(BoatClosure::starts_on.asc())
                .order_by(BoatClosure::id.asc())
                .get()
                .await?,
            "trips" => trips
                .iter()
                .map(|trip| json!({ "id": trip.tour_package_id, "title": trip.tour_package.title }))
                .collect::<Vec<Value>>(),
            "vehicle" => vehicle.without_relations(),
        },
    ))
}
