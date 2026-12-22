use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::reviews;
use crate::{pictures, tenancy};

/// What the company says about itself. There is no page until it has written something.
pub async fn show() -> laravel::Result<Page> {
    let company = tenancy::company().await?;
    let text = company.about.or_abort(404)?;
    let mut about = Head::new()
        .title(format!("About {}", company.name))
        .description(format!("Who runs the trips of {}, and how to reach us.", company.name))
        .canonical()
        .og_type(OgType::Website);

    if let Some(photo) = &company.about_photo {
        about = about.link(pictures::preload(&photo.name, photo.width, "92vw"));

        if let Some(file) = photo.files().pop() {
            let address = format!("{}/pictures/{file}", tenancy::company_url(&company.slug));
            about = about.og_image(OgImage::new(address).alt(&photo.description));
        }
    }

    head::merge(about);
    let ratings = reviews::ratings().await?;

    Ok(inertia::render(
        "public/About",
        props! {
            "text" => text,
            "photo" => company.about_photo,
            "score" => reviews::score(&reviews::sum(ratings.values()))?,
        },
    ))
}
