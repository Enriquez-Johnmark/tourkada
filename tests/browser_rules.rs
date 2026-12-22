use app::models::{PackagePhoto, TourPackage};
use app::testing::red_carabao;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const FONT: &str = "/fonts/instrument-sans-5.3.1-latin.woff2";

fn nonce(page: &TestResponse) -> String {
    let policy = page.header("content-security-policy").unwrap_or_default();
    let (_, rest) = policy.split_once("script-src 'nonce-").expect("scripts need a nonce");

    rest.split('\'').next().unwrap_or_default().to_owned()
}

#[laravel::test]
async fn only_our_own_scripts_run(app: Application) -> laravel::Result<()> {
    red_carabao().await?;

    let page = app.get("/").await;
    let first = nonce(&page);
    assert_eq!(first.len(), 32);
    assert!(
        !page
            .header("content-security-policy")
            .unwrap_or_default()
            .contains("script-src 'self'")
    );
    // A nonce that stays the same could be copied into an attack...
    assert_ne!(first, nonce(&app.get("/").await));
    // Pages that fail are pages too...
    assert_eq!(nonce(&app.get("/nothing-here").await).len(), 32);

    Ok(())
}

#[laravel::test]
async fn browsers_keep_files_whose_name_changes_with_them(app: Application) -> laravel::Result<()> {
    red_carabao().await?;

    app.get(FONT)
        .await
        .assert_ok()
        .assert_header("cache-control", "public, max-age=31536000, immutable");

    for changing in ["/fonts/gone.woff2", "/", "/login"] {
        let answer = app.get(changing).await;
        let kept = answer.header("cache-control").unwrap_or_default().to_owned();
        assert!(!kept.contains("immutable"), "{changing}: {kept}");
    }

    Ok(())
}

#[laravel::test]
async fn pages_are_sent_compressed(app: Application) -> laravel::Result<()> {
    red_carabao().await?;

    app.get("/")
        .header("accept-encoding", "br")
        .await
        .assert_header("content-encoding", "br");
    app.get(FONT)
        .header("accept-encoding", "br")
        .await
        .assert_header_missing("content-encoding");

    Ok(())
}

#[laravel::test]
async fn a_trips_main_photo_is_asked_for_at_once(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let package = create!(TourPackage::factory().published() { slug: "bohol-day-tour" }).await?;
    create!(PackagePhoto::factory() { tour_package: &package, name: "beach", width: 1200 }).await?;

    let page = app.get("/tours/bohol-day-tour").await.text().to_owned();

    assert!(
        page.contains("/pictures/beach-480.jpg 480w, /pictures/beach-960.jpg 960w, /pictures/beach-1200.jpg 1200w")
    );

    Ok(())
}

#[laravel::test]
async fn browsers_come_back_over_https_only_when_they_used_it(app: Application) -> laravel::Result<()> {
    red_carabao().await?;

    app.get("https://red-carabao.tourkada.test/")
        .await
        .assert_header("strict-transport-security", "max-age=31536000");
    app.get("http://red-carabao.tourkada.test/")
        .await
        .assert_header_missing("strict-transport-security");

    Ok(())
}
