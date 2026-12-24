use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};

use crate::http::handlers::public::places;
use crate::tenancy;

/// Everywhere the company goes. A company in one area has no such page, and one place alone is no choice.
pub async fn index() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let destinations = places::to_choose_from(company.reach()).await?;

    if destinations.is_empty() {
        return Err(laravel::abort(404));
    }

    let names: Vec<&str> = destinations.iter().filter_map(|place| place["name"].as_str()).collect();
    head::merge(
        Head::new()
            .title("Destinations")
            .description(format!("Where {} goes: {}.", company.name, names.join(", ")))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render(
        "public/Destinations",
        props! { "destinations" => destinations },
    ))
}
