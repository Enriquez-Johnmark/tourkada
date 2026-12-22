use app::models::{Company, PackagePhoto, PackageStatus, Post, TourPackage, User};
use app::testing::{isla_verde, red_carabao};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const SITE: &str = "http://red-carabao.tourkada.test";

async fn bohol() -> laravel::Result<TourPackage> {
    create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
        summary: "Hills, tarsiers & lunch on the river.",
    })
    .await
}

#[laravel::test]
async fn search_engines_find_every_public_page_and_nothing_else(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    isla_verde("owner@isla-verde.test").await?;
    bohol().await?;
    create!(TourPackage::factory() { slug: "a-draft" }).await?;
    create!(TourPackage::factory() { slug: "an-old-trip", status: PackageStatus::Archived }).await?;
    let list = async || app.get("/sitemap.xml").await.text().to_owned();

    let addresses = async || {
        list()
            .await
            .split("<loc>")
            .skip(1)
            .map(|part| part.split("</loc>").next().unwrap_or_default().replace("&#x2f;", "/"))
            .collect::<Vec<_>>()
    };
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml");
    assert_eq!(
        addresses().await,
        [
            format!("{SITE}/"),
            format!("{SITE}/contact"),
            format!("{SITE}/tours/bohol-day-tour")
        ]
    );

    create!(Post::factory().published() { slug: "tips" }).await?;
    create!(Post::factory() { slug: "unfinished" }).await?;
    assert_eq!(
        addresses().await[3..],
        [format!("{SITE}/blog"), format!("{SITE}/blog/tips")]
    );

    app.get("/robots.txt")
        .await
        .assert_see(&format!("Sitemap: {SITE}/sitemap.xml"));
    app.get("http://admin.tourkada.test/robots.txt")
        .await
        .assert_ok()
        .assert_dont_see("Sitemap");
    app.get("http://admin.tourkada.test/sitemap.xml")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_trip_says_what_it_is_before_anyone_opens_it(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let mut package = bohol().await?;

    app.get("/tours/bohol-day-tour?utm_source=news")
        .await
        .assert_head()
        .title("Bohol Day Tour · Red Carabao")
        .meta("description", "Hills, tarsiers & lunch on the river.")
        .meta("og:site_name", "Red Carabao")
        .link("canonical", &format!("{SITE}/tours/bohol-day-tour"))
        .schema("Product")
        .schema("BreadcrumbList")
        .missing("og:image")
        .missing("robots");

    // The company can write its own words for search results...
    create!(PackagePhoto::factory() { tour_package: &package, name: "boat", width: 1200 }).await?;
    update!(package {
        seo_title: "Bohol tour from Tagbilaran",
        seo_description: "Leaves every morning."
    })
    .await?;
    let page = app.get("/tours/bohol-day-tour").await;
    page.assert_head()
        .title("Bohol tour from Tagbilaran · Red Carabao")
        .meta("description", "Leaves every morning.")
        .meta("og:image", &format!("{SITE}/pictures/boat-1200.jpg"));
    page.assert_see("3500.00");

    update!(package {
        status: PackageStatus::Archived
    })
    .await?;
    app.get("/tours/bohol-day-tour")
        .await
        .assert_head()
        .meta("robots", "noindex, nofollow");

    Ok(())
}

#[laravel::test]
async fn the_front_page_and_the_blog_name_the_company(app: Application) -> laravel::Result<()> {
    let mut company: Company = red_carabao().await?;
    update!(company {
        contact_phone: "+63 917 555 0100",
        // A name can hold what a title template gives a meaning to...
        name: "100%s Bohol",
    })
    .await?;
    create!(Post::factory().published() { title: "What to pack", slug: "tips", category: "Tips" }).await?;

    app.get("/?guests=3")
        .await
        .assert_head()
        .title("Trips you can book · 100s Bohol")
        .link("canonical", SITE)
        .schema("TravelAgency")
        .missing("robots");
    app.get("/blog").await.assert_head().missing("robots");
    app.get("/blog?category=Tips")
        .await
        .assert_head()
        .meta("robots", "noindex, follow");
    app.get("/blog/tips")
        .await
        .assert_head()
        .title("What to pack · 100s Bohol")
        .schema("BlogPosting")
        .missing("robots");

    Ok(())
}

#[laravel::test]
async fn portal_and_booking_pages_stay_out_of_search_results(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;

    for page in ["/login", "/forgot-password", "/my-booking"] {
        app.get(page)
            .await
            .assert_ok()
            .assert_head()
            .has("robots")
            .meta("robots", "none");
    }

    for page in ["/setup", "/bookings", "/packages", "/posts", "/settings"] {
        app.get(page)
            .acting_as(&ana)
            .await
            .assert_ok()
            .assert_head()
            .meta("robots", "none");
    }

    Ok(())
}
