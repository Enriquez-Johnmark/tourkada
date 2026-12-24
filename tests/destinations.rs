use app::models::{
    AuditAction, AuditLog, Company, Departure, DepartureStatus, PackageStatus, PlaceText, TourPackage, TripReach, User,
};
use app::testing::{isla_verde, red_carabao};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::{Value, json};

const SITE: &str = "http://red-carabao.tourkada.test";
const REACH: &str = "/settings/site/places";

/// It is 1 January 2027, at 9 in the morning in the Philippines.
async fn company(app: &Application, reach: TripReach) -> laravel::Result<Company> {
    let mut company = red_carabao().await?;
    update!(company { trip_reach: reach }).await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    Ok(company)
}

/// A published trip that leaves on 10 January.
async fn trip(title: &str, place: Option<&str>, country: &str) -> laravel::Result<TourPackage> {
    let package = create!(TourPackage::factory().published() { title: title, place: place, country: country }).await?;
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: &package,
        departs_on: date(2027, 1, 10),
        decision_on: date(2027, 1, 8),
        capacity: 10,
    })
    .await?;

    Ok(package)
}

async fn map(app: &Application) -> String {
    app.get("/sitemap.xml").await.text().replace("&#x2f;", "/")
}

fn names(places: &[Value]) -> Vec<&str> {
    places.iter().filter_map(|place| place["name"].as_str()).collect()
}

#[laravel::test]
async fn a_company_in_one_area_shows_its_trips_first(app: Application) -> laravel::Result<()> {
    company(&app, TripReach::OneArea).await?;
    trip("Big Lagoon", Some("El Nido"), "PH").await?;
    trip("Twin Lagoon", Some("Coron"), "PH").await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.destinations", false)
        .has_count("tours", 2)
        .has_count("places", 0);
    app.get("/destinations").await.assert_not_found();
    assert!(!map(&app).await.contains("/destinations"));
    // An address that someone kept still works...
    app.get("/places/coron").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_company_in_one_country_has_a_menu_of_places(app: Application) -> laravel::Result<()> {
    let mut company = company(&app, TripReach::OneCountry).await?;
    trip("Big Lagoon", Some("El Nido"), "PH").await?;
    create!(TourPackage::factory() { title: "A draft", place: "Cebu" }).await?;

    // One place is nothing to choose from, and a draft is not a place yet...
    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.destinations", false);
    app.get("/destinations").await.assert_not_found();

    trip("Twin Lagoon", Some("Coron"), "PH").await?;

    // A company that never answered gets the same...
    for reach in [Some(TripReach::OneCountry), None] {
        update!(company { trip_reach: reach }).await?;
        app.get("/destinations")
            .await
            .assert_inertia()
            .component("public/Destinations")
            .equals("site.has.destinations", true)
            .satisfies("destinations", |places: Vec<Value>| {
                names(&places) == ["Coron", "El Nido"]
            })
            .equals("destinations.0.href", "/places/coron")
            .equals("destinations.0.trips", 1);
    }

    app.get("/destinations")
        .await
        .assert_head()
        .title("Destinations · Red Carabao")
        .meta("description", "Where Red Carabao goes: Coron, El Nido.")
        .link("canonical", &format!("{SITE}/destinations"))
        .missing("robots");
    let map = map(&app).await;
    assert!(map.contains(&format!("<loc>{SITE}/destinations</loc>")));
    assert!(!map.contains("/countries/"));
    // Its trips say no country, and nobody is asked for one...
    app.get("/countries/philippines").await.assert_not_found();
    app.get("/?country=VN")
        .await
        .assert_inertia()
        .has_count("tours", 2)
        .equals("tours.0.country", Value::Null)
        .has_count("choices.countries", 0)
        .equals("filters.country", Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_company_in_several_countries_shows_those_first(app: Application) -> laravel::Result<()> {
    company(&app, TripReach::SeveralCountries).await?;
    trip("Big Lagoon", Some("El Nido"), "PH").await?;
    trip("Twin Lagoon", Some("Coron"), "PH").await?;

    // The places, until there is a second country...
    app.get("/destinations")
        .await
        .assert_inertia()
        .satisfies("destinations", |places: Vec<Value>| {
            names(&places) == ["Coron", "El Nido"]
        });

    let bay = trip("The bay", Some("Ha Long"), "VN").await?;
    trip("Old town", Some("Hoi An"), "VN").await?;
    trip("Night train", None, "VN").await?;

    app.get("/destinations")
        .await
        .assert_inertia()
        .equals("site.has.destinations", true)
        .satisfies("destinations", |countries: Vec<Value>| {
            names(&countries) == ["Philippines", "Vietnam"]
        })
        .equals("destinations.1.href", "/countries/vietnam")
        .equals("destinations.1.trips", 3);

    app.get("/countries/vietnam")
        .await
        .assert_inertia()
        .component("public/Place")
        .equals("place.name", "Vietnam")
        .satisfies("inside", |places: Vec<Value>| names(&places) == ["Ha Long", "Hoi An"])
        // Also the trip that names no place...
        .has_count("tours", 3)
        .equals("filter", json!({ "country": "VN" }))
        .satisfies("others", |countries: Vec<Value>| names(&countries) == ["Philippines"]);
    app.get("/countries/vietnam")
        .await
        .assert_head()
        .title("Trips in Vietnam · Red Carabao")
        .link("canonical", &format!("{SITE}/countries/vietnam"))
        .missing("robots");
    app.get("/countries/philippines")
        .await
        .assert_head()
        .title("Trips in the Philippines · Red Carabao");
    app.get("/countries/japan").await.assert_not_found();

    app.get("/places/ha-long")
        .await
        .assert_inertia()
        .equals(
            "country",
            json!({ "name": "Vietnam", "in_words": "Vietnam", "href": "/countries/vietnam" }),
        )
        .equals("filter", json!({ "place": "Ha Long" }))
        .has_count("inside", 0)
        .satisfies("others", |places: Vec<Value>| names(&places) == ["Hoi An"]);
    app.get(format!("/tours/{}", bay.slug))
        .await
        .assert_inertia()
        .equals("tour.country.name", "Vietnam")
        .equals("tour.time_zone", "Asia/Manila");

    let map = map(&app).await;
    for page in [
        "destinations",
        "countries/philippines",
        "countries/vietnam",
        "places/ha-long",
    ] {
        assert!(
            map.contains(&format!("<loc>{SITE}/{page}</loc>")),
            "{page} can't be found"
        );
    }

    Ok(())
}

#[laravel::test]
async fn guests_search_by_country(app: Application) -> laravel::Result<()> {
    company(&app, TripReach::SeveralCountries).await?;
    trip("Twin Lagoon", Some("Coron"), "PH").await?;
    trip("The bay", Some("Ha Long"), "VN").await?;
    trip("Old town", Some("Hoi An"), "VN").await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("tours", 3)
        .has_count("places", 2)
        .equals("choices.countries", json!([["Philippines", "PH"], ["Vietnam", "VN"]]))
        .equals("choices.places", json!(["Coron", "Ha Long", "Hoi An"]));
    app.get("/?country=VN")
        .await
        .assert_inertia()
        .has_count("tours", 2)
        .equals("tours.0.country", "Vietnam")
        .equals("filters.country", "VN")
        .has_count("choices.countries", 2)
        // Only what that country has...
        .equals("choices.places", json!(["Ha Long", "Hoi An"]));
    app.get("/?country=VN&place=Coron")
        .await
        .assert_inertia()
        .has_count("tours", 0);

    Ok(())
}

#[laravel::test]
async fn an_admin_changes_it_at_any_time_and_loses_nothing(app: Application) -> laravel::Result<()> {
    let mut company = red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    trip("Twin Lagoon", Some("Coron"), "PH").await?;
    let bay = trip("The bay", Some("Ha Long"), "VN").await?;
    create!(PlaceText::factory() { slug: "ha-long", name: "Ha Long", body: "Green rocks in a quiet sea." }).await?;
    let choose = async |reach: &str| app.put(REACH).acting_as(&admin).form([("trip_reach", reach)]).await;
    let waits = async || -> bool {
        let page = app.get("/setup").acting_as(&admin).await;
        page.text().contains("trip_reach")
    };
    let asks = async || {
        app.get(format!("/packages/{}/edit", bay.id))
            .acting_as(&admin)
            .await
            .assert_inertia()
    };

    // Setup asks it once...
    app.get(REACH)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("reach", Value::Null);
    assert!(waits().await);

    for wrong in ["", "everywhere"] {
        choose(wrong).await.assert_invalid(&["trip_reach"]);
    }

    choose("several_countries").await.assert_redirect_to(REACH);
    assert!(!waits().await);
    asks()
        .await
        .equals("package.country", "VN")
        .satisfies("countries", |codes: Vec<String>| codes.contains(&"JP".to_owned()));
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::CompanyUpdated))
        .first_or_fail()
        .await?;
    assert_eq!(
        entry.after.as_ref().map(|values| values["trip_reach"].clone()),
        Some(json!("several_countries"))
    );

    // ...and back again, with every country and text still there.
    choose("one_area").await.assert_valid(&[]);
    asks().await.has_count("countries", 0).equals("package.country", "VN");
    app.get("/countries/vietnam").await.assert_not_found();
    choose("several_countries").await.assert_valid(&[]);
    app.get("/countries/vietnam").await.assert_ok();
    app.get("/places/ha-long")
        .await
        .assert_inertia()
        .equals("text", "Green rocks in a quiet sea.");
    company = Company::find_or_fail(company.id).await?;
    assert_eq!(company.trip_reach, Some(TripReach::SeveralCountries));

    Ok(())
}

#[laravel::test]
async fn destinations_show_only_their_own_company(app: Application) -> laravel::Result<()> {
    company(&app, TripReach::SeveralCountries).await?;
    trip("Twin Lagoon", Some("Coron"), "PH").await?;
    let other = isla_verde("maya@example.com").await?;
    let mut theirs = other.package.clone();
    update!(theirs {
        status: PackageStatus::Published,
        title: "Their temple",
        place: "Kyoto",
        country: "JP"
    })
    .await?;

    // One company's second country never makes a choice for the other...
    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.destinations", false);
    app.get("/destinations").await.assert_not_found();
    app.get("/countries/japan").await.assert_not_found();
    trip("The bay", Some("Ha Long"), "VN").await?;
    app.get("/destinations")
        .await
        .assert_ok()
        .assert_see("Vietnam")
        .assert_dont_see("Japan");

    Ok(())
}
