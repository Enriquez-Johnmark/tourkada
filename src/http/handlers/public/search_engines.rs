use laravel::prelude::*;
use laravel::view::View;
use serde_json::{Value, json};

use crate::actions;
use crate::http::handlers::public::{self, places, posts, tours};
use crate::models::{CompanyStatus, PackageStatus, PlaceText, Post, Review, TourPackage, TripReach};
use crate::tenancy::{self, Site};

/// Tell search engines where the list of pages is. Pages to leave out say so themselves, because a search engine
/// that may not open a page can't read that.
pub async fn robots(request: Request) -> laravel::Result<String> {
    let mut text = "User-agent: *\nDisallow:\n".to_owned();

    if let Some(Site::Company(company)) = request.extension::<Site>()
        && company.status == CompanyStatus::Active
    {
        text += &format!("\nSitemap: {}/sitemap.xml\n", tenancy::company_url(&company.slug));
    }

    Ok(text)
}

/// Every page of the company's site that people should find.
pub async fn sitemap() -> laravel::Result<View> {
    let company = tenancy::company().await?;
    let site = tenancy::company_url(&company.slug);
    let packages = TourPackage::trips()
        .filter(TourPackage::status.eq(PackageStatus::Published))
        .order_by(TourPackage::id.asc())
        .get()
        .await?;
    let posts = Post::query()
        .filter(Post::is_live())
        .order_by(Post::id.asc())
        .get()
        .await?;
    let boats = if company.rents_boats {
        actions::boats::on_offer().await?
    } else {
        Vec::new()
    };
    let rides = if company.rents_vans {
        actions::rides::on_offer().await?
    } else {
        Vec::new()
    };
    let mut pages: Vec<Value> = vec![
        json!({ "url": format!("{site}/") }),
        json!({ "url": format!("{site}/contact") }),
    ];

    for (page, has_page) in [
        ("about", company.about.is_some()),
        ("our-impact", company.impact.is_some()),
        ("private-trips", company.takes_private_trips),
        ("boats", !boats.is_empty()),
        ("vans", !rides.is_empty()),
        ("gift-vouchers", actions::gift_vouchers::are_on_sale(&company).await?),
        ("news", company.sends_news),
        ("registration", company.bir_certificate.is_some()),
        ("questions", !company.questions.is_empty()),
        ("reviews", Review::query().filter(Review::is_shown()).exists().await?),
    ] {
        if has_page {
            pages.push(json!({ "url": format!("{site}/{page}") }));
        }
    }

    pages.extend(boats.iter().filter_map(|boat| {
        let path = public::boats::path(boat.slug.as_deref()?);

        Some(json!({ "url": format!("{site}{path}"), "changed": boat.updated_at }))
    }));
    pages.extend(rides.iter().map(|ride| {
        let package = &ride.tour_package;

        json!({ "url": format!("{site}{}", public::rides::path(&package.slug)), "changed": package.updated_at })
    }));
    pages.extend(
        packages
            .iter()
            .map(|package| json!({ "url": format!("{site}{}", tours::path(package)), "changed": package.updated_at })),
    );

    let texts = PlaceText::query().get().await?;

    for place in places::all().await? {
        let text = texts.iter().find(|text| text.slug == place.slug);
        let changed = place
            .packages
            .iter()
            .map(|package| package.updated_at)
            .chain(text.map(|text| text.updated_at))
            .max();
        pages.push(json!({ "url": format!("{site}{}", places::path(&place.slug)), "changed": changed }));
    }

    if places::is_choice(company.reach()).await? {
        pages.push(json!({ "url": format!("{site}/destinations") }));
    }

    if company.reach() == TripReach::SeveralCountries {
        for country in places::all_countries().await? {
            let changed = country.packages.iter().map(|package| package.updated_at).max();
            pages.push(json!({ "url": format!("{site}{}", places::country_path(&country.slug)), "changed": changed }));
        }
    }

    if !posts.is_empty() {
        pages.push(json!({ "url": format!("{site}/blog") }));
    }

    pages.extend(
        posts
            .iter()
            .map(|post| json!({ "url": format!("{site}{}", posts::path(post)), "changed": post.updated_at })),
    );

    Ok(view("sitemap", data! { pages }).with_header("content-type", "application/xml"))
}
