use app::mail::{StaffAlert, StaffInvitation};
use app::models::{Company, CompanyStatus, User};
use app::tenancy::{self, Tenant};
use laravel::mail;
use laravel::model::update;
use laravel::testing::prelude::*;

const PLATFORM: &str = "http://admin.tourkada.test";

async fn owner() -> laravel::Result<User> {
    tenancy::within(Tenant::Platform, async || {
        User::factory().platform_admin().create().await
    })
    .await
}

#[laravel::test]
async fn the_first_platform_admin_is_created_from_the_server(app: Application) -> laravel::Result<()> {
    app.command("platform:admin")
        .expects_question("What is their name?", "Olive")
        .expects_question("What is their email address?", "Olive@Example.com")
        .expects_password("Choose a password (at least 12 characters)", "a-much-longer-password")
        .await
        .assert_successful();

    let signed_in = app
        .post(format!("{PLATFORM}/login"))
        .form([("email", "olive@example.com"), ("password", "a-much-longer-password")])
        .await;
    signed_in.assert_authenticated();

    app.get(format!("{PLATFORM}/portal"))
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to(format!("{PLATFORM}/account/two-step"));

    Ok(())
}

#[laravel::test]
async fn a_new_company_starts_with_an_invited_admin_who_can_set_it_up(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let owner = owner().await?;

    app.post(format!("{PLATFORM}/companies"))
        .form([
            ("name", "Isla Verde Tours"),
            ("slug", "Isla-Verde"),
            ("admin_name", "Liza"),
            ("admin_email", "Liza@Example.com"),
        ])
        .acting_as(&owner)
        .await
        .assert_redirect();

    let invitation = mail.queued::<StaffInvitation>()[0].mailable().url.clone();
    assert!(invitation.starts_with("http://isla-verde.tourkada.test/invitations/"));

    let accepted = app
        .post(&invitation)
        .form([
            ("password", "a-much-longer-password"),
            ("password_confirmation", "a-much-longer-password"),
        ])
        .await;
    accepted.assert_authenticated();

    // The first Admin sets up two-step sign-in before anything else...
    app.get("http://isla-verde.tourkada.test/portal")
        .with_cookies_from(&accepted)
        .await
        .assert_redirect_to("http://isla-verde.tourkada.test/account/two-step");
    let mut liza = User::first_where(User::email.eq("liza@example.com")).await?.unwrap();
    update!(liza {
        two_step_secret: "a-secret-only-for-tests",
        two_step_confirmed_at: laravel::now(),
    })
    .await?;

    app.get("http://isla-verde.tourkada.test/portal")
        .with_cookies_from(&accepted)
        .await
        .assert_redirect_to("http://isla-verde.tourkada.test/setup");
    app.get("http://isla-verde.tourkada.test/setup")
        .with_cookies_from(&accepted)
        .await
        .assert_inertia()
        .component("Setup")
        .equals("site.name", "Isla Verde Tours")
        .has_count("missing", 4);

    // The company's history names Tourkada, while the platform keeps its own entry...
    let company = Company::first_where(Company::slug.eq("isla-verde")).await?.unwrap();
    app.assert_database_has(
        "audit_logs",
        json!({
            "company_id": company.id, "action": "staff_invited", "actor_name": format!("{} (Tourkada)", owner.name)
        }),
    )
    .await;
    app.assert_database_has("audit_logs", json!({ "company_id": null, "action": "company_created" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn unusable_web_addresses_are_refused(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let owner = owner().await?;

    for slug in [
        "admin",
        "www",
        "red-carabao",
        "ab",
        "-tours",
        "two words",
        "a.b.c",
        "tours--x",
    ] {
        app.post(format!("{PLATFORM}/companies"))
            .form([
                ("name", "X"),
                ("slug", slug),
                ("admin_name", "X"),
                ("admin_email", "x@example.com"),
            ])
            .acting_as(&owner)
            .await
            .assert_invalid(&["slug"]);
    }

    assert_eq!(Company::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn suspending_or_closing_a_company_shuts_its_site_until_it_returns(app: Application) -> laravel::Result<()> {
    let company = app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let owner = owner().await?;
    let signed_in = app::testing::sign_in(&app, &admin).await?;
    let path = format!("{PLATFORM}/companies/{}", company.id);

    app.post(format!("{path}/suspension"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let paused = app.get("/packages").with_cookies_from(&signed_in).await;
    paused.assert_forbidden();
    paused.assert_inertia().component("Paused");
    app.post("/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await
        .assert_forbidden();

    app.delete(format!("{path}/suspension"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get("/packages").with_cookies_from(&signed_in).await.assert_ok();

    app.post(format!("{path}/closure"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get("/packages")
        .with_cookies_from(&signed_in)
        .await
        .assert_not_found();

    app.delete(format!("{path}/closure"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get("/packages").with_cookies_from(&signed_in).await.assert_ok();
    assert_eq!(Company::find_or_fail(company.id).await?.status, CompanyStatus::Active);

    Ok(())
}

#[laravel::test]
async fn a_company_with_no_working_admin_can_be_given_one(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let company = app::testing::red_carabao().await?;
    let active = User::factory().admin().create().await?;
    let owner = owner().await?;
    let invite = |email: &str| {
        app.post(format!("{PLATFORM}/companies/{}/admins", company.id))
            .form([("name", "Liza"), ("email", email)])
            .acting_as(&owner)
    };

    invite("liza@example.com").await.assert_redirect();
    invite("liza@example.com").await.assert_redirect();
    invite(&active.email).await.assert_invalid(&["email"]);

    // The Admin who may have lost their phone still hears about each one...
    let told = mail.queued::<StaffAlert>();
    assert!(told.len() == 2 && told[0].has_to(&active.email));
    assert!(told[0].html().unwrap().contains("suspend the new account"));

    let links = mail.queued::<StaffInvitation>();
    app.get(&links[0].mailable().url).await.assert_forbidden();
    app.get(&links[1].mailable().url).await.assert_ok();

    // Two Admins can help each other, so nobody from outside may add a third...
    User::factory().admin().create().await?;
    invite("mallory@example.com").await.assert_invalid(&["email"]);
    assert_eq!(
        User::query()
            .filter(User::email.eq("mallory@example.com"))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn only_the_platform_team_manages_companies(app: Application) -> laravel::Result<()> {
    let company = app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;

    app.get("/companies").acting_as(&admin).await.assert_forbidden();
    app.post(format!("/companies/{}/suspension", company.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    // The platform team doesn't get a company's packages or settings through this. `tests/team.rs` covers staff...
    let owner = owner().await?;
    for path in ["/packages", "/settings", "/setup"] {
        app.get(format!("{PLATFORM}{path}"))
            .acting_as(&owner)
            .await
            .assert_forbidden();
    }
    app.get(format!("{PLATFORM}/audit-log"))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn an_admin_changes_the_companys_details(app: Application) -> laravel::Result<()> {
    let company = app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let save = |color: &str| {
        app.put("/settings")
            .form([
                ("name", "Red Carabao Travel"),
                ("contact_email", "hello@example.com"),
                ("brand_color", color),
                ("cancellation_fees[0][days_before]", "0"),
                ("cancellation_fees[0][percent]", "100"),
            ])
            .acting_as(&admin)
    };

    for color in ["#ffee99", "red", "#12345", "#9b2c1f;}"] {
        save(color).await.assert_invalid(&["brand_color"]);
    }

    save("#9B2C1F").await.assert_redirect_to("/settings");

    let company = Company::find_or_fail(company.id).await?;
    assert_eq!(company.brand_color.as_deref(), Some("#9b2c1f"));
    assert_eq!(company.slug, "red-carabao");
    app.assert_database_has(
        "audit_logs",
        json!({ "action": "company_updated", "actor_id": admin.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_front_door_sends_people_to_their_company(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let find = |company: &str| app.post("http://tourkada.test/sign-in").form([("company", company)]);

    app.get("http://tourkada.test/sign-in")
        .await
        .assert_inertia()
        .component("FrontDoor");
    app.get("http://tourkada.test/login").await.assert_not_found();
    app.get("http://nobody-here.tourkada.test/login")
        .await
        .assert_not_found();

    app.get("http://nobody-here.tourkada.test/")
        .await
        .assert_redirect_to("http://tourkada.test/sign-in");

    for typed in ["Red-Carabao", "https://red-carabao.tourkada.test/login"] {
        find(typed)
            .await
            .assert_redirect_to("http://red-carabao.tourkada.test/login");
    }

    find("nobody-here").await.assert_invalid(&["company"]);

    Ok(())
}
