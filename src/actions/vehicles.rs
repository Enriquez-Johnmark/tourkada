use std::borrow::Cow;

use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::audit::{self, Auditable};
use crate::actions::departures::lock;
use crate::actions::{atomically, boats};
use crate::models::{AuditAction, AuditArea, Departure, User, Vehicle, VehicleKind};

/// Vehicles of one kind with fewer seats than there are guests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Shortage {
    pub kind: VehicleKind,
    pub seats: i64,
}

/// Where the guests don't fit. The same guests ride to the pier and then sail, so the seats on the road and on the
/// water never add up. Nothing is short while nothing is chosen.
pub fn shortages<'a>(vehicles: impl IntoIterator<Item = &'a Vehicle>, guests: i64) -> Vec<Shortage> {
    let (mut road, mut boat) = (None, None);

    for vehicle in vehicles {
        let seats = match vehicle.kind {
            VehicleKind::Road => &mut road,
            VehicleKind::Boat => &mut boat,
        };
        *seats = Some(seats.unwrap_or(0) + i64::from(vehicle.seats));
    }

    [(VehicleKind::Road, road), (VehicleKind::Boat, boat)]
        .into_iter()
        .filter_map(|(kind, seats)| Some(Shortage { kind, seats: seats? }))
        .filter(|shortage| shortage.seats < guests)
        .collect()
}

/// What carries the guests of a departure, as the audit log keeps it.
#[derive(Serialize)]
pub struct Fleet {
    departure: Departure,
    vehicles: Vec<String>,
}

impl Auditable for Fleet {
    const AREA: AuditArea = AuditArea::Departure;

    fn audit_id(&self) -> u64 {
        self.departure.id
    }

    fn audit_label(&self) -> Cow<'_, str> {
        self.departure.audit_label()
    }

    fn audit_fields(&self) -> serde_json::Result<Value> {
        Ok(json!({ "vehicles": self.vehicles }))
    }
}

/// Choose what carries the guests. Too few seats, or two trips at once for one boat, are allowed, because the page warns
/// about them.
pub async fn assign(actor: &User, departure_id: u64, vehicle_ids: &[u64]) -> laravel::Result<()> {
    atomically(async || {
        let departure = lock(departure_id).await?;

        if departure.status.is_final() {
            invalid!(vehicle_ids => format!(
                "This departure is {}, so its vans and boats can't change.",
                departure.status.word()
            ));
        }

        if departure.is_ride() {
            invalid!(vehicle_ids => "A guest booked this van for themselves. Choose another van for the ride instead.");
        }

        let chosen = Vehicle::query()
            .filter(Vehicle::id.is_in(vehicle_ids.iter().copied()) & Vehicle::retired_at.is_null())
            .count()
            .await?;

        if chosen != u64::try_from(vehicle_ids.len())? {
            invalid!(vehicle_ids => "Something you chose is out of use. Check the list and save again.");
        }

        if let Some(boat) = departure.boat_id.filter(|boat| !vehicle_ids.contains(boat)) {
            let boat = Vehicle::find_or_fail(boat).await?;
            invalid!(vehicle_ids => format!("The group booked {}, so this trip keeps it.", boat.name));
        }

        let had: Vec<u64> = departure
            .vehicles()
            .get()
            .await?
            .iter()
            .map(|vehicle| vehicle.id)
            .collect();
        let added = vehicle_ids.iter().copied().filter(|id| !had.contains(id)).collect();
        boats::refuse_booked(&departure, &added).await?;

        let before = fleet(&departure).await?;
        departure.vehicles().sync(vehicle_ids).await?;
        let after = fleet(&departure).await?;

        audit::updated(actor, AuditAction::DepartureVehiclesChanged, &before, &after).await
    })
    .await
}

pub async fn fleet(departure: &Departure) -> laravel::Result<Fleet> {
    let vehicles = departure
        .vehicles()
        .query()
        .order_by(Vehicle::name.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;

    Ok(Fleet {
        departure: departure.clone(),
        vehicles: vehicles.into_iter().map(|vehicle| vehicle.name).collect(),
    })
}

/// Take a vehicle out of use, or bring it back. Departures that have it keep it until someone changes them.
pub async fn retire(actor: &User, id: u64, retired_at: Option<Timestamp>) -> laravel::Result<()> {
    atomically(async || {
        let before = Vehicle::query()
            .filter(Vehicle::id.eq(id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;

        if before.retired_at.is_some() == retired_at.is_some() {
            return Ok(());
        }

        let mut after = before.clone();
        update!(after { retired_at: retired_at }).await?;
        let action = match retired_at {
            Some(_) => AuditAction::VehicleRetired,
            None => AuditAction::VehicleReturned,
        };

        audit::updated(actor, action, &before, &after).await
    })
    .await
}
