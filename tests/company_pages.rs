use app::actions::data_exports;
use app::models::{AuditAction, AuditLog, TourPackage, User};
use app::tenancy;
use app::testing::{isla_verde, red_carabao};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const PAGE: &str = "/settings/site";
const FIRST_PAGE: &str = "/settings/site/first-page";
const LOOK: &str = "/settings/site/look";

#[laravel::test]
async fn an_admin_writes_the_pages_that_visitors_read(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;

    // Without anything to read there is no page, and nothing links to one...
    for page in ["/about", "/our-impact", "/questions"] {
        app.get(page).await.assert_not_found();
    }
    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.impact", false)
        .equals("site.has.about", false)
        .equals("site.has.questions", false);
    let map = app.get("/sitemap.xml").await;
    map.assert_dont_see("/our-impact<");
    map.assert_dont_see("/about<").assert_dont_see("/questions<");

    app.put(PAGE)
        .acting_as(&admin)
        .json(json!({
            "about": "We are a family from **Tagbilaran**.",
            "impact": "Every guide lives on the island.",
            "questions": [
                { "question": "Can we bring children?", "answer": "Yes, from 3 years." },
                { "question": "What if it rains?", "answer": "We go, with ponchos." },
            ],
        }))
        .await
        .assert_valid(&[]);

    app.get("/about")
        .await
        .assert_inertia()
        .component("public/About")
        .equals("text", "We are a family from **Tagbilaran**.");
    app.get("/our-impact")
        .await
        .assert_inertia()
        .component("public/Impact")
        .equals("text", "Every guide lives on the island.");
    app.get("/questions")
        .await
        .assert_inertia()
        .component("public/Questions")
        .equals("questions.1.answer", "We go, with ponchos.");
    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.impact", true)
        .equals("site.has.about", true)
        .equals("site.has.questions", true);
    app.get("/sitemap.xml")
        .await
        .assert_see("/our-impact<")
        .assert_see("/about<")
        .assert_see("/questions<");

    app.put(PAGE)
        .acting_as(&admin)
        .json(json!({ "about": "", "impact": "", "questions": [] }))
        .await
        .assert_valid(&[]);
    for page in ["/about", "/our-impact", "/questions"] {
        app.get(page).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn a_question_needs_an_answer(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;

    app.put(PAGE)
        .acting_as(&admin)
        .json(json!({ "about": null, "questions": [{ "question": "Can we bring children?", "answer": "" }] }))
        .await
        .assert_invalid(&["questions.0.answer"]);
    app.put(PAGE)
        .acting_as(&admin)
        .json(json!({ "questions": vec![json!({ "question": "Why?", "answer": "Because." }); 31] }))
        .await
        .assert_invalid(&["questions"]);

    Ok(())
}

#[laravel::test]
async fn the_photo_of_a_company_is_replaced_and_removed(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let send = async |description: &str| {
        app.post("/settings/site/photo")
            .acting_as(&admin)
            .attach("photo", Attachment::fake_image("team.png", 900, 600))
            .form([("description", description)])
            .await
    };

    send("").await.assert_invalid(&["description"]);
    send("Our team at the pier").await.assert_valid(&[]);
    let first = tenancy::company().await?.about_photo.expect("a photo").files();
    send("Our team on the boat").await.assert_valid(&[]);
    let second = tenancy::company().await?.about_photo.expect("a photo").files();
    app.get(format!("/pictures/{}", first[0])).await.assert_not_found();
    app.get(format!("/pictures/{}", second[0])).await.assert_ok();
    let export = data_exports::zip().await?;
    assert!(String::from_utf8_lossy(&export).contains(second.last().expect("a file")));

    // The history says what the photo shows, not what its file is called...
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::CompanyUpdated))
        .order_by(AuditLog::id.desc())
        .first_or_fail()
        .await?;
    assert_eq!(entry.before, Some(json!({ "about_photo": "Our team at the pier" })));
    assert_eq!(entry.after, Some(json!({ "about_photo": "Our team on the boat" })));

    app.delete("/settings/site/photo")
        .acting_as(&admin)
        .await
        .assert_valid(&[]);
    app.get(format!("/pictures/{}", second[0])).await.assert_not_found();
    app.get(PAGE)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("photo", Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_company_chooses_the_top_of_its_first_page(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    red_carabao().await?;
    isla_verde("owner@isla-verde.test").await?;
    let admin = User::factory().admin().create().await?;
    let nothing = json!({ "headline": null, "text": null, "photo": null });
    let send = async |fields: &[(&str, &str)], photo: Option<&str>| {
        let request = app.post(FIRST_PAGE).acting_as(&admin);
        let request = match photo {
            Some(name) => request.attach("photo", Attachment::fake_image(name, 1200, 800)),
            None => request,
        };

        request.form(fields).await
    };
    let files = async || {
        tenancy::company()
            .await
            .map(|company| company.headline_photo.map(|photo| photo.files()).unwrap_or_default())
    };

    app.get("/").await.assert_inertia().equals("first_page", &nothing);

    send(&[("headline", &"a".repeat(71))], None)
        .await
        .assert_invalid(&["headline"]);
    send(&[("headline", "Bohol by boat")], Some("boat.png"))
        .await
        .assert_invalid(&["description"]);
    assert_eq!(files().await?, Vec::<String>::new());

    let words = [
        ("headline", "Bohol by boat"),
        ("headline_text", "With people who live here."),
    ];
    let boat = [&words[..], &[("description", "A boat"), ("removes_photo", "0")]].concat();
    send(&boat, Some("boat.png")).await.assert_valid(&[]);
    let first = files().await?;
    let page = app.get("/").await;
    page.assert_see(&format!("/pictures/{}", first.last().expect("a file")));
    page.assert_inertia()
        .equals("first_page.headline", "Bohol by boat")
        .equals("first_page.text", "With people who live here.")
        .equals("first_page.photo.description", "A boat");

    // Only the words change, and the photo stays...
    send(&[("headline", "Bohol at sea"), ("description", "A white boat")], None)
        .await
        .assert_valid(&[]);
    assert_eq!(files().await?, first);
    send(&[("headline", "Bohol at sea")], None)
        .await
        .assert_invalid(&["description"]);
    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(
        entry.after,
        Some(json!({ "headline": "Bohol at sea", "headline_text": null, "headline_photo": "A white boat" }))
    );

    send(&boat, Some("other.png")).await.assert_valid(&[]);
    let second = files().await?;
    app.get(format!("/pictures/{}", first[0])).await.assert_not_found();
    app.get(format!("/pictures/{}", second[0])).await.assert_ok();
    let export = data_exports::zip().await?;
    assert!(String::from_utf8_lossy(&export).contains(second.last().expect("a file")));

    // Another company's site keeps its own first page...
    app.get("http://isla-verde.tourkada.test/")
        .await
        .assert_dont_see("Bohol by boat")
        .assert_inertia()
        .equals("first_page", &nothing);

    send(&[("removes_photo", "1")], None).await.assert_valid(&[]);
    app.get(format!("/pictures/{}", second[0])).await.assert_not_found();
    app.get("/").await.assert_inertia().equals("first_page", &nothing);

    Ok(())
}

#[laravel::test]
async fn the_pages_of_another_company_stay_there(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    isla_verde("owner@isla-verde.test").await?;

    app.get("/about").await.assert_not_found();
    app.get("http://isla-verde.tourkada.test/about")
        .await
        .assert_see("The Isla Verde Family");
    app.get("/our-impact").await.assert_not_found();
    app.get("http://isla-verde.tourkada.test/our-impact")
        .await
        .assert_see("Isla Verde plants mangroves");
    app.get("/questions").await.assert_not_found();
    app.get("http://isla-verde.tourkada.test/questions")
        .await
        .assert_see("Where is Isla Verde?");

    Ok(())
}

#[laravel::test]
async fn the_booking_button_opens_only_this_company(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    isla_verde("isla-verde@example.com").await?;
    let admin = User::factory().admin().create().await?;
    let shown = create!(TourPackage::factory().published() { title: "Bohol Day Tour", slug: "bohol-day-tour" }).await?;
    TourPackage::factory().create().await?;

    app.get("/settings/button")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("url", "http://red-carabao.tourkada.test/")
        .has_count("packages", 1)
        .equals("packages.0.title", &shown.title)
        .equals(
            "packages.0.url",
            "http://red-carabao.tourkada.test/tours/bohol-day-tour",
        );

    Ok(())
}

#[laravel::test]
async fn an_admin_chooses_the_look_of_the_site(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let save = async |theme: &str, color: &str| {
        app.put(LOOK)
            .acting_as(&admin)
            .form([("theme", theme), ("brand_color", color)])
            .await
    };
    let site = async || app.get("/").await.assert_inertia();

    site().await.equals("site.theme", "island");
    app.get("/setup")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("missing", |missing: Vec<String>| {
            missing.contains(&"brand_color".to_owned())
        });

    // The color is put into the page's styles, and white words have to be easy to read on it...
    for color in ["", "#ffee99", "red", "#12345", "#9b2c1f;}"] {
        save("lagoon", color).await.assert_invalid(&["brand_color"]);
    }
    save("neon", "#0b72a8").await.assert_invalid(&["theme"]);
    site().await.equals("site.theme", "island");

    save("lagoon", "#0B72A8").await.assert_redirect_to(LOOK);
    site()
        .await
        .equals("site.theme", "lagoon")
        .equals("site.brand_color", "#0b72a8");
    app.get("/setup")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("missing", |missing: Vec<String>| {
            !missing.contains(&"brand_color".to_owned())
        });

    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::CompanyUpdated))
        .first_or_fail()
        .await?;
    assert_eq!(
        entry.after,
        Some(json!({ "brand_color": "#0b72a8", "theme": "lagoon" }))
    );

    Ok(())
}
