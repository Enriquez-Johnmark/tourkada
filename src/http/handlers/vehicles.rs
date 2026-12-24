use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, invalid};

use crate::actions::{atomically, audit};
use crate::models::{AuditAction, PortalPolicy, User, Vehicle, VehicleKind};
use crate::tenancy;

#[laravel::input(fills = Vehicle)]
#[validate(authorize(PortalPolicy::manage_packages), rules = Self::rules)]
pub struct VehicleForm {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required)]
    kind: VehicleKind,
    #[validate(required, min_value(1), max_value(1000))]
    seats: i32,
}

impl VehicleForm {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = if request.method() == "POST" {
            Rule::unique(Vehicle::name)
        } else {
            let vehicle: Vehicle = request.bound().await?;
            Rule::unique(Vehicle::name).ignore(vehicle.id)
        };

        Ok(rules.field("name", [unique]))
    }
}

pub async fn index() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let vehicles = Vehicle::query()
        .order_by(Vehicle::name.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "vehicles/Index",
        props! {
            "vehicles" => vehicles,
            "rents_boats" => company.rents_boats,
            "rents_vans" => company.rents_vans,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<VehicleForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let vehicle = create!(Vehicle { ..&form }).await?;
        audit::created(Some(&actor), AuditAction::VehicleAdded, &vehicle).await
    })
    .await?;
    inertia::flash("toast", format!("{} added.", form.name))?;

    Ok(redirect!(index))
}

pub async fn edit(vehicle: Vehicle) -> Page {
    inertia::render("vehicles/Edit", props! { "vehicle" => vehicle })
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    before: Vehicle,
    Valid(form): Valid<VehicleForm>,
) -> laravel::Result<Redirect> {
    if before.is_offered && form.kind != VehicleKind::Boat {
        invalid!(kind => "Guests can book this boat on your site. Take it off there first.");
    }

    atomically(async || {
        let mut after = before.clone();
        update!(after { ..&form }).await?;
        audit::updated(&actor, AuditAction::VehicleUpdated, &before, &after).await
    })
    .await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(index))
}
