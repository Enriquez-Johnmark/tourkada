use app::jobs::ForgetOldDemonstrations;
use app::mail::StaffAlert;
use app::models::{DemonstrationRequest, User};
use app::tenancy::{self, Tenant};
use app::testing::red_carabao;
use laravel::mail;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const FRONT_DOOR: &str = "http://tourkada.test";

const DETAILS: [(&str, &str); 4] = [
    ("name", "Kai Reyes"),
    ("company", "Siargao Surf Trips"),
    ("email", "Kai@example.com"),
    ("message", "Can agents book too?"),
];

#[laravel::test]
async fn a_company_asks_and_the_team_is_told(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let home = red_carabao().await?;
    User::factory().admin().create().await?;
    let olive = tenancy::within(Tenant::Platform, async || {
        User::factory().platform_admin().create().await
    })
    .await?;
    let ask = || app.post(format!("{FRONT_DOOR}/demonstration"));

    ask()
        .form([("name", "Kai"), ("email", "not an address")])
        .await
        .assert_invalid(&["company", "email"]);
    // A program that fills in everything...
    ask()
        .form([DETAILS.as_slice(), &[("website", "https://example.com")]].concat())
        .await
        .assert_invalid(&["email"]);
    assert_eq!(DemonstrationRequest::query().count().await?, 0);

    ask().form(DETAILS).await.assert_redirect_to("/");
    let request = DemonstrationRequest::query().sole().await?;
    assert_eq!(request.email, "kai@example.com");

    // Only the team hears, and the email could be forwarded, so it doesn't say who asks...
    let told = mail.queued::<StaffAlert>();
    assert_eq!(told.len(), 1);
    assert!(told[0].has_to(&olive.email));
    let html = told[0].html().unwrap();
    assert!(html.contains("http://admin.tourkada.test/demonstrations"), "{html}");
    assert!(!html.contains("Siargao") && !html.contains("kai@"), "{html}");

    app.get("http://admin.tourkada.test/demonstrations")
        .acting_as(&olive)
        .await
        .assert_inertia()
        .equals("requests.data.0.message", "Can agents book too?");
    tenancy::within(Tenant::Company(home.id), async || {
        assert_eq!(DemonstrationRequest::query().count().await?, 0, "a company reads it");
        Ok(())
    })
    .await?;

    app.delete(format!("http://admin.tourkada.test/demonstrations/{}", request.id))
        .acting_as(&olive)
        .await
        .assert_redirect();
    assert_eq!(DemonstrationRequest::query().count().await?, 0);

    // The form is on Tourkada's own website only...
    app.post("/demonstration").form(DETAILS).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn nobody_floods_the_team(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let ask = async || app.post(format!("{FRONT_DOOR}/demonstration")).form(DETAILS).await;

    for _ in 0..5 {
        ask().await.assert_valid(&[]);
    }

    ask().await.assert_invalid(&["email"]);
    assert_eq!(DemonstrationRequest::query().count().await?, 5);

    Ok(())
}

#[laravel::test]
async fn a_request_is_gone_after_the_days_we_promise(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    app.freeze_time();
    app.post(format!("{FRONT_DOOR}/demonstration"))
        .form(DETAILS)
        .await
        .assert_valid(&[]);

    app.travel((179 * 24).hours());
    app.job(ForgetOldDemonstrations).await.assert_succeeded();
    assert_eq!(DemonstrationRequest::query().count().await?, 1);

    app.travel(25.hours());
    app.job(ForgetOldDemonstrations).await.assert_succeeded();
    assert_eq!(DemonstrationRequest::query().count().await?, 0);

    Ok(())
}
