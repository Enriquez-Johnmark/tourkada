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

#[laravel::test]
async fn an_admin_writes_the_pages_that_visitors_read(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;

    // Without anything to read there is no page, and nothing links to one...
    for page in ["/about", "/questions"] {
        app.get(page).await.assert_not_found();
    }
    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.about", false)
        .equals("site.has.questions", false);
    let map = app.get("/sitemap.xml").await;
    map.assert_dont_see("/about<").assert_dont_see("/questions<");

    app.put(PAGE)
        .acting_as(&admin)
        .json(json!({
            "about": "We are a family from **Tagbilaran**.",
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
    app.get("/questions")
        .await
        .assert_inertia()
        .component("public/Questions")
        .equals("questions.1.answer", "We go, with ponchos.");
    app.get("/")
        .await
        .assert_inertia()
        .equals("site.has.about", true)
        .equals("site.has.questions", true);
    app.get("/sitemap.xml")
        .await
        .assert_see("/about<")
        .assert_see("/questions<");

    app.put(PAGE)
        .acting_as(&admin)
        .json(json!({ "about": "", "questions": [] }))
        .await
        .assert_valid(&[]);
    for page in ["/about", "/questions"] {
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
async fn the_pages_of_another_company_stay_there(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    isla_verde("owner@isla-verde.test").await?;

    app.get("/about").await.assert_not_found();
    app.get("http://isla-verde.tourkada.test/about")
        .await
        .assert_see("The Isla Verde Family");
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
