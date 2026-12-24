use laravel::inertia::Page;
use laravel::prelude::*;

use crate::http::handlers::public::places::{self, Destination};
use crate::models::TripReach;
use crate::tenancy;

/// A country, with its places and all of its trips. Only for a company that says it goes to several.
pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    if company.reach() != TripReach::SeveralCountries {
        return Err(laravel::abort(404));
    }

    let mut countries = places::all_countries().await?;
    let index = countries
        .iter()
        .position(|country| country.slug == slug)
        .or_abort(404)?;
    let country = countries.remove(index);
    let inside = places::group(country.packages.clone());

    places::render(Destination {
        path: places::country_path(&country.slug),
        is_country: true,
        text: None,
        posts: Vec::new(),
        country: None,
        inside: places::in_list(&inside).await?,
        others: places::countries_in_list(&countries).await?,
        place: country,
    })
    .await
}
