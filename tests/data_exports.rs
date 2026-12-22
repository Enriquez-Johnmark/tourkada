use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use app::actions::data_exports;
use app::models::{AuditAction, AuditLog, User};
use app::tenancy::{self, Tenant};
use app::testing::{isla_verde, red_carabao};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::Value;
use zip::ZipArchive;

/// The files inside, by name.
fn unpack(archive: Vec<u8>) -> BTreeMap<String, String> {
    let mut archive = ZipArchive::new(Cursor::new(archive)).unwrap();

    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index(index).unwrap();
            let name = file.name().unwrap().into_owned();
            let mut text = String::new();
            file.read_to_string(&mut text).unwrap();

            (name, text)
        })
        .collect()
}

async fn ask(app: &Application, user: &User, password: &str) -> TestResponse {
    app.post("/settings/export")
        .form([("current_password", password)])
        .acting_as(user)
        .await
}

/// The link that the page shows after asking.
async fn link_for(app: &Application, user: &User) -> String {
    let asked = ask(app, user, "password").await;
    asked.assert_redirect_to("/settings/export");
    let page = app
        .get("/settings/export")
        .with_cookies_from(&asked)
        .acting_as(user)
        .await
        .text();
    let (_, json) = page.split_once("type=\"application/json\">").unwrap();
    let (json, _) = json.split_once("</script>").unwrap();
    let page: Value = serde_json::from_str(json).unwrap();

    page["flash"]["download_url"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn the_file_holds_every_table_of_one_company_and_no_secrets(_app: Application) -> laravel::Result<()> {
    let company = red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let other = isla_verde("liza@example.com").await?;
    let export = async |company| {
        let archive = tenancy::within(Tenant::Company(company), async || data_exports::zip().await).await?;

        Ok::<_, laravel::Error>(unpack(archive))
    };

    let theirs = export(other.company.id).await?;
    assert!(theirs["company.csv"].contains("Isla Verde"));
    assert!(theirs["packages.csv"].contains("Isla Verde Dive"));
    assert!(theirs["guests.csv"].contains("Isla Verde Guest"));
    assert!(theirs["bookings.csv"].contains(&other.booking.reference));
    assert!(theirs["blackout-dates.csv"].contains("Isla Verde Fiesta"));
    assert!(theirs["staff.csv"].contains("liza@example.com"));
    assert!(!theirs["staff.csv"].contains("Nothing here yet"));
    assert!(!theirs["departure-staff.csv"].contains("Nothing here yet"));
    assert!(!theirs["schedules.csv"].contains("Nothing here yet"));

    let ours = export(company.id).await?;
    assert!(ours["staff.csv"].contains(&ana.email));
    for (name, text) in ours.iter().chain(&theirs) {
        assert!(!text.contains("password"), "{name}");
        assert!(!text.contains("secret"), "{name}");
        assert!(!text.contains("token"), "{name}");
        assert!(!text.contains("recovery"), "{name}");
    }
    for (name, text) in &ours {
        assert!(!text.contains("Isla Verde"), "{name}");
        assert!(text.starts_with('\u{feff}'), "{name}");
    }

    // A new company table needs a file of its own, next to the company itself...
    let tables = db::query!(
        "SELECT count(*) AS tables FROM information_schema.columns
         WHERE column_name = 'company_id' AND table_schema = current_schema()"
    )
    .select()
    .await?;
    assert_eq!(i64::try_from(ours.len())?, tables[0].try_get::<i64>("tables")? + 1);

    Ok(())
}

#[laravel::test]
async fn the_link_is_only_for_an_admin_of_that_company_and_expires(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let marco = User::factory().create().await?;
    let other = isla_verde("liza@example.com").await?;

    ask(&app, &ana, "wrong").await.assert_invalid(&["current_password"]);
    ask(&app, &marco, "password").await.assert_forbidden();
    assert_eq!(AuditLog::query().count().await?, 0);

    let link = link_for(&app, &ana).await;
    let entry = AuditLog::query().first_or_fail().await?;
    assert_eq!(
        (entry.action, entry.actor_id),
        (AuditAction::CompanyDataExported, Some(ana.id))
    );

    let file = app.get(&link).acting_as(&ana).await;
    file.assert_ok()
        .assert_header_contains("content-disposition", "red-carabao-");
    let bare = link.split('?').next().unwrap();
    app.get(bare).acting_as(&ana).await.assert_forbidden();
    app.get(&link).acting_as(&marco).await.assert_forbidden();
    app.get(&link)
        .await
        .assert_redirect_to("http://red-carabao.tourkada.test/login");
    app.get(link.replace("red-carabao", "isla-verde"))
        .acting_as(&other.admin)
        .await
        .assert_forbidden();

    app.travel(31.minutes());
    app.get(&link).acting_as(&ana).await.assert_forbidden();

    Ok(())
}
