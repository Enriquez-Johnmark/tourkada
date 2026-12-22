use app::models::{AuditAction, AuditLog, Company, Role, TourPackage, User};
use app::tenancy::{self, Tenant};
use app::testing::{isla_verde, red_carabao};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};

const PLATFORM: &str = "http://admin.tourkada.test";
const HOME: &str = "http://red-carabao.tourkada.test";

/// Ana is Red Carabao's Admin, and Olive works for Tourkada.
struct Help {
    company: Company,
    ana: User,
    olive: User,
}

async fn help(app: &Application) -> laravel::Result<Help> {
    let company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    Ok(Help {
        company,
        ana: create!(User::factory().admin() { name: "Ana" }).await?,
        olive: tenancy::within(Tenant::Platform, async || {
            create!(User::factory().platform_admin() { name: "Olive" }).await
        })
        .await?,
    })
}

impl Help {
    async fn allow(&self, app: &Application) {
        app.post("/settings/support")
            .acting_as(&self.ana)
            .await
            .assert_redirect_to("/settings/support");
    }

    async fn start(&self, app: &Application, company: &Company) -> TestResponse {
        app.post(format!("{PLATFORM}/companies/{}/support-visits", company.id))
            .form([("reason", "Ana can't find a booking")])
            .acting_as(&self.olive)
            .await
    }

    /// Follow the link that starts a visit, and return the response that signed the visitor in.
    async fn visit(&self, app: &Application) -> TestResponse {
        let started = self.start(app, &self.company).await;
        let visiting = app.get(link(&started)).await;
        visiting.assert_authenticated();

        visiting
    }
}

fn link(started: &TestResponse) -> String {
    started.header("location").expect("the visit has a link").to_owned()
}

async fn visitor() -> laravel::Result<User> {
    User::query().filter(User::role.eq(Role::Support)).first_or_fail().await
}

#[laravel::test]
async fn nobody_visits_before_an_admin_allows_it(app: Application) -> laravel::Result<()> {
    let help = help(&app).await?;
    help.start(&app, &help.company).await.assert_invalid(&["reason"]);
    help.allow(&app).await;
    app.post(format!("{PLATFORM}/companies/{}/support-visits", help.company.id))
        .form([("reason", "")])
        .acting_as(&help.olive)
        .await
        .assert_invalid(&["reason"]);

    // One company's permission says nothing about another...
    let other = isla_verde("liza@example.com").await?.company;
    help.start(&app, &other).await.assert_invalid(&["reason"]);

    app.travel(25.hours());
    help.start(&app, &help.company).await.assert_invalid(&["reason"]);
    assert_eq!(User::query().filter(User::role.eq(Role::Support)).count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_company_sees_who_came_when_why_and_what_they_changed(app: Application) -> laravel::Result<()> {
    let help = help(&app).await?;
    let package = TourPackage::factory().create().await?;
    help.allow(&app).await;
    app.get("/packages")
        .acting_as(&help.ana)
        .await
        .assert_inertia()
        .has_count("support.visitors", 0);

    let visiting = help.visit(&app).await;
    app.post(format!("{HOME}/packages/{}/archive", package.id))
        .with_cookies_from(&visiting)
        .await
        .assert_redirect();

    app.get("/packages")
        .acting_as(&help.ana)
        .await
        .assert_inertia()
        .equals("support.visitors.0", "Olive (Tourkada)");
    let entries = AuditLog::query()
        .filter(AuditLog::action.is_in([AuditAction::SupportVisitStarted, AuditAction::PackageArchived]))
        .order_by(AuditLog::id.asc())
        .get()
        .await?;
    // The team keeps its own record of the visit...
    assert_eq!(entries.len(), 3);
    assert!(
        entries
            .iter()
            .all(|entry| entry.actor_name.as_deref() == Some("Olive (Tourkada)"))
    );
    app.get("/audit-log?search=Olive")
        .acting_as(&help.ana)
        .await
        .assert_see("Ana can't find a booking")
        .assert_see("package_archived");

    Ok(())
}

#[laravel::test]
async fn a_visit_ends_by_itself(app: Application) -> laravel::Result<()> {
    let help = help(&app).await?;
    help.allow(&app).await;

    // Within the last hour, so that an idle session isn't what ends it...
    app.travel(23.hours());
    let visiting = help.visit(&app).await;
    let packages = async || app.get(format!("{HOME}/packages")).with_cookies_from(&visiting).await;

    app.travel(50.minutes());
    packages().await.assert_ok();
    app.travel(11.minutes());
    packages().await.assert_redirect_to(format!("{HOME}/login"));

    Ok(())
}

#[laravel::test]
async fn an_admin_ends_every_visit_at_once(app: Application) -> laravel::Result<()> {
    let help = help(&app).await?;
    let packages =
        async |visiting: &TestResponse| app.get(format!("{HOME}/packages")).with_cookies_from(visiting).await;
    let stop = async || app.delete("/settings/support").acting_as(&help.ana).await;

    help.allow(&app).await;
    let first = help.visit(&app).await;
    packages(&first).await.assert_ok();
    stop().await.assert_redirect();
    help.start(&app, &help.company).await.assert_invalid(&["reason"]);

    // Allowing another visit doesn't bring the old one back...
    help.allow(&app).await;
    let second = help.visit(&app).await;
    packages(&first).await.assert_redirect_to(format!("{HOME}/login"));
    packages(&second).await.assert_ok();

    stop().await.assert_redirect();
    packages(&second).await.assert_redirect_to(format!("{HOME}/login"));

    Ok(())
}

#[laravel::test]
async fn a_visit_link_works_once_and_only_at_its_company(app: Application) -> laravel::Result<()> {
    let help = help(&app).await?;
    isla_verde("liza@example.com").await?;
    help.allow(&app).await;
    let url = link(&help.start(&app, &help.company).await);
    assert!(url.starts_with(&format!("{HOME}/support-visits/")));

    app.get(url.replace(HOME, "http://isla-verde.tourkada.test"))
        .await
        .assert_forbidden();
    app.get(&url).await.assert_authenticated();
    app.get(&url).await.assert_forbidden();

    let late = link(&help.start(&app, &help.company).await);
    app.travel(2.minutes());
    app.get(&late).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn staff_pages_leave_visitors_out(app: Application) -> laravel::Result<()> {
    let help = help(&app).await?;
    help.allow(&app).await;
    help.start(&app, &help.company).await.assert_redirect();
    let visitor = visitor().await?;

    app.get("/staff")
        .acting_as(&help.ana)
        .await
        .assert_dont_see(&visitor.email);
    app.get(format!("/staff/{}/edit", visitor.id))
        .acting_as(&help.ana)
        .await
        .assert_not_found();
    // Nobody can give a colleague this role, or turn a visitor into a colleague...
    app.post("/staff")
        .form([("name", "Eve"), ("email", "eve@example.com"), ("role", "support")])
        .acting_as(&help.ana)
        .await
        .assert_invalid(&["role"]);
    app.put(format!("/staff/{}", visitor.id))
        .form([("name", "Eve"), ("email", "eve@example.com"), ("role", "manager")])
        .acting_as(&help.ana)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn someone_who_leaves_the_team_loses_their_visits(app: Application) -> laravel::Result<()> {
    let help = help(&app).await?;
    let boss = tenancy::within(Tenant::Platform, async || {
        User::factory().platform_admin().create().await
    })
    .await?;
    help.allow(&app).await;
    let page = async |visiting: &TestResponse| app.get(format!("{HOME}/packages")).with_cookies_from(visiting).await;
    let member = format!("{PLATFORM}/staff/{}", help.olive.id);

    let visiting = help.visit(&app).await;
    page(&visiting).await.assert_ok();
    app.delete(format!("{member}/sessions"))
        .acting_as(&boss)
        .await
        .assert_redirect();
    page(&visiting).await.assert_redirect();

    let visiting = help.visit(&app).await;
    page(&visiting).await.assert_ok();
    app.post(format!("{member}/suspension"))
        .acting_as(&boss)
        .await
        .assert_redirect();
    page(&visiting).await.assert_redirect();

    app.delete(format!("{member}/suspension"))
        .acting_as(&boss)
        .await
        .assert_redirect();
    let visiting = help.visit(&app).await;
    page(&visiting).await.assert_ok();
    app.delete(&member).acting_as(&boss).await.assert_redirect();
    page(&visiting).await.assert_redirect();

    Ok(())
}
