use app::models::{
    AuditAction, AuditLog, Departure, DepartureStatus, HiddenBecause, PackagePhoto, PackageStatus, PlaceText, Post,
    Review, TourPackage, User,
};
use app::tenancy::{self, Tenant};
use app::testing::{isla_verde, red_carabao};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

const SITE: &str = "http://red-carabao.tourkada.test";

/// It is 1 January 2027, at 9 in the morning in the Philippines.
async fn company(app: &Application) -> laravel::Result<()> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    Ok(())
}

async fn package(title: &str, place: &str) -> laravel::Result<TourPackage> {
    create!(TourPackage::factory().published() { title: title, place: place }).await
}

async fn trip(package: &TourPackage, day: Date) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: package,
        departs_on: day,
        decision_on: day,
        capacity: 10,
    })
    .await
}

async fn photo(package: &TourPackage, position: i32, name: &str) -> laravel::Result<PackagePhoto> {
    create!(PackagePhoto::factory() { tour_package: package, position: position, name: name }).await
}

#[laravel::test]
async fn a_place_has_its_trips_photos_reviews_and_posts(app: Application) -> laravel::Result<()> {
    company(&app).await?;
    let anda = package("Anda", "Bohol").await?;
    let hills = package("The hills", "Bohol").await?;
    let waiting = package("A trip without dates", "Bohol").await?;
    let siquijor = package("Siquijor", "Siquijor").await?;
    trip(&anda, date(2027, 1, 20)).await?;
    trip(&hills, date(2027, 1, 10)).await?;
    trip(&siquijor, date(2027, 1, 5)).await?;
    // One group booked this date for itself, so nobody else hears of it.
    let mut secret = trip(&waiting, date(2027, 1, 8)).await?;
    update!(secret {
        is_private: true,
        private_code: "FORONEGROUPONLY"
    })
    .await?;

    for (package, position, name) in [
        (&anda, 0, "anda-main"),
        (&anda, 1, "anda-second"),
        (&anda, 2, "anda-third"),
        (&hills, 0, "hills-main"),
        (&hills, 1, "hills-second"),
        (&siquijor, 0, "siquijor-main"),
    ] {
        photo(package, position, name).await?;
    }

    create!(Review::factory() { tour_package: &anda, rating: 5 }).await?;
    create!(Review::factory() { tour_package: &hills, rating: 4 }).await?;
    create!(Review::factory() { tour_package: &siquijor, rating: 1 }).await?;
    create!(Review::factory() {
        tour_package: &anda,
        rating: 1,
        hidden_because: HiddenBecause::Offensive
    })
    .await?;
    let tagged = |tag: &str| vec![tag.to_owned()];
    create!(Post::factory().published() { title: "What to pack", slug: "tagged", tags: tagged("bohol") }).await?;
    create!(Post::factory().published() { title: "Why BOHOL is green", slug: "titled" }).await?;
    create!(Post::factory().published() { title: "The Boholano kitchen", slug: "another-word" }).await?;
    create!(Post::factory() { title: "Bohol, unfinished", slug: "a-draft" }).await?;

    app.get("/places/bohol")
        .await
        .assert_inertia()
        .component("public/Place")
        .equals("place.name", "Bohol")
        .has_count("tours", 3)
        .equals("tours.0.title", "The hills")
        .equals("tours.1.title", "Anda")
        .equals("tours.2.title", "A trip without dates")
        .has_count("tours.2.dates", 0)
        // The cards show the main ones, and each trip gives its next one in turn.
        .has_count("photos", 3)
        .equals("photos.0.name", "anda-second")
        .equals("photos.1.name", "hills-second")
        .equals("photos.2.name", "anda-third")
        .equals("score.count", 2)
        .equals("score.average", 4.5)
        .has_count("reviews", 2)
        .satisfies("posts", |posts: Vec<Value>| {
            let mut slugs: Vec<_> = posts.iter().map(|post| post["slug"].as_str().unwrap()).collect();
            slugs.sort_unstable();
            slugs == ["tagged", "titled"]
        })
        .has_count("others", 1)
        .equals("others.0.name", "Siquijor");

    // A photo that isn't on a card yet comes first, and the main one if there is no other...
    app.get("/")
        .await
        .assert_inertia()
        .has_count("places", 2)
        .equals("places.0.name", "Bohol")
        .equals("places.0.trips", 3)
        .equals("places.0.photo.name", "anda-second")
        .equals("places.1.photo.name", "siquijor-main");
    app.get(format!("/tours/{}", anda.slug))
        .await
        .assert_inertia()
        .equals("tour.place_slug", "bohol");

    Ok(())
}

#[laravel::test]
async fn a_place_is_found_until_no_trip_goes_there(app: Application) -> laravel::Result<()> {
    company(&app).await?;
    let mut package = package("City walk", "Parañaque").await?;
    create!(TourPackage::factory() { title: "A draft", place: "Cebu" }).await?;
    photo(&package, 0, "church").await?;

    app.get("/places/paranaque")
        .await
        .assert_head()
        .title("Trips in Parañaque · Red Carabao")
        .meta(
            "description",
            "Go to Parañaque with Red Carabao: City walk. See the dates, prices and seats left.",
        )
        .link("canonical", &format!("{SITE}/places/paranaque"))
        .meta("og:image", &format!("{SITE}/pictures/church-1200.jpg"))
        .schema("BreadcrumbList")
        .missing("robots");
    let map = async || app.get("/sitemap.xml").await.text().replace("&#x2f;", "/");
    assert!(map().await.contains(&format!("<loc>{SITE}/places/paranaque</loc>")));
    assert!(!map().await.contains("/places/cebu"));
    app.get("/places/cebu").await.assert_not_found();
    // One place is nothing to choose from...
    app.get("/").await.assert_inertia().has_count("places", 0);

    update!(package {
        status: PackageStatus::Archived
    })
    .await?;
    app.get("/places/paranaque").await.assert_not_found();
    assert!(!map().await.contains("/places/"));

    Ok(())
}

#[laravel::test]
async fn a_place_shows_only_its_own_company(app: Application) -> laravel::Result<()> {
    company(&app).await?;
    package("Our Bohol trip", "Bohol").await?;
    let other = isla_verde("maya@example.com").await?;
    let mut theirs = other.package.clone();
    update!(theirs {
        status: PackageStatus::Published,
        title: "Their dive",
        place: "Dauin"
    })
    .await?;

    // They wrote about a place that both go to...
    tenancy::within(Tenant::Company(other.company.id), async || {
        create!(PlaceText::factory() { slug: "bohol", name: "Bohol", body: "Their words about Bohol." }).await
    })
    .await?;

    app.get("/places/dauin").await.assert_not_found();
    app.get("/places/bohol")
        .await
        .assert_ok()
        .assert_dont_see("Their dive")
        .assert_dont_see("Their words")
        .assert_dont_see("Dauin");
    app.get("http://isla-verde.tourkada.test/places/dauin")
        .await
        .assert_see("Their dive");
    app.get("http://isla-verde.tourkada.test/places/bohol")
        .await
        .assert_not_found();

    update!(theirs { place: "Bohol" }).await?;
    app.get("/places/bohol")
        .await
        .assert_inertia()
        .has_count("tours", 1)
        .equals("tours.0.title", "Our Bohol trip");

    Ok(())
}

#[laravel::test]
async fn an_admin_writes_about_a_place(app: Application) -> laravel::Result<()> {
    company(&app).await?;
    let mut package = package("Anda", "Bohol").await?;
    create!(TourPackage::factory() { title: "A draft", place: "Cebu" }).await?;
    create!(TourPackage::factory() { place: "Leyte", status: PackageStatus::Archived }).await?;
    let admin = User::factory().admin().create().await?;
    let save = async |place: &str, body: &str| {
        app.put(format!("/settings/site/places/{place}"))
            .acting_as(&admin)
            .form([("body", body)])
            .await
    };
    let list = async || {
        app.get("/settings/site/places")
            .acting_as(&admin)
            .await
            .assert_inertia()
    };

    list()
        .await
        .component("place-texts/Index")
        .has_count("places", 2)
        .equals("places.0.name", "Bohol")
        .equals("places.0.has_page", true)
        .equals("places.0.body", Value::Null)
        .equals("places.1.name", "Cebu")
        .equals("places.1.has_page", false);
    app.get("/places/bohol")
        .await
        .assert_inertia()
        .equals("text", Value::Null);

    save("bohol", &"a".repeat(2001)).await.assert_invalid(&["body"]);
    save("leyte", "Nobody goes there now.").await.assert_not_found();
    save("bohol", "Hills and **rivers**.").await.assert_valid(&[]);
    app.get("/places/bohol")
        .await
        .assert_inertia()
        .equals("text", "Hills and **rivers**.");
    app.get("/settings/site/places/bohol/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("place-texts/Edit")
        .equals("place.body", "Hills and **rivers**.");

    // Saving it again changes the same text, and the text outlives the last trip...
    save("bohol", "Quiet rivers.").await.assert_valid(&[]);
    update!(package {
        status: PackageStatus::Archived
    })
    .await?;
    app.get("/places/bohol").await.assert_not_found();
    list()
        .await
        .has_count("places", 2)
        .equals("places.0.has_page", false)
        .equals("places.0.body", "Quiet rivers.");
    save("bohol", "").await.assert_valid(&[]);
    list().await.has_count("places", 1);

    let history = AuditLog::query()
        .filter(AuditLog::subject_label.eq("Bohol"))
        .order_by(AuditLog::id.asc())
        .get()
        .await?;
    let actions: Vec<_> = history.iter().map(|entry| entry.action).collect();
    assert_eq!(
        actions,
        [
            AuditAction::PlaceTextCreated,
            AuditAction::PlaceTextUpdated,
            AuditAction::PlaceTextDeleted
        ]
    );
    assert_eq!(history[1].after, Some(json!({ "body": "Quiet rivers." })));

    Ok(())
}
