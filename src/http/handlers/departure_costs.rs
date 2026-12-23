use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions;
use crate::models::{Cost, Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct CostsForm {
    #[serde(default)]
    #[validate(max_items(50))]
    costs: Vec<Cost>,
}

/// What a trip costs, next to what its guests owe.
pub async fn edit(mut departure: Departure) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;
    let latest = match departure.costs.is_empty() {
        true => actions::costs::latest_with_costs(&departure).await?,
        false => None,
    };
    let money = actions::costs::money(std::slice::from_ref(&departure)).await?;

    Ok(inertia::render(
        "departures/Costs",
        props! {
            "costs" => &*departure.costs,
            "latest" => latest.map(|other| json!({ "departs_on": other.departs_on, "costs": &*other.costs })),
            "money" => money.get(&departure.id).copied().unwrap_or_default(),
            "departure" => json!({
                "id": departure.id,
                "title": departure.tour_package.title,
                "departs_on": departure.departs_on,
            }),
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<CostsForm>,
) -> laravel::Result<Redirect> {
    actions::costs::save(&actor, departure.id, form.costs).await?;
    inertia::flash("toast", "Costs saved.")?;

    Ok(Redirect::back())
}
