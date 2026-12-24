use laravel::context;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::{audit, date_wishes};
use crate::http::handlers::public::waiting_list;
use crate::models::{PackageStatus, TourPackage};

#[laravel::input]
#[validate(anyone)]
pub struct DateWishForm {
    #[validate(required, email, max_length(255), label = "email address")]
    email: String,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

/// Someone wants to hear when this trip has a date.
pub async fn store(Params(slug): Params<String>, input: ValidRequest<DateWishForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let package = TourPackage::query()
        .filter(TourPackage::slug.eq(&slug) & TourPackage::status.eq(PackageStatus::Published))
        .first()
        .await?
        .or_abort(404)?;

    if form.website.is_some() {
        invalid!(email => "We couldn't take this address. Call us and we'll help.");
    }

    waiting_list::limit(&request, &form.email).await?;
    context::add_hidden(audit::CUSTOMER, true);
    date_wishes::join(package.id, &form.email).await?;

    Ok(Redirect::back())
}
