use app::models::{AuditAction, AuditLog, Company, Notice, User};
use app::tenancy::{self, Tenant};
use app::testing::red_carabao;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

const PLATFORM: &str = "http://admin.tourkada.test";

async fn member() -> laravel::Result<User> {
    tenancy::within(Tenant::Platform, async || {
        User::factory().platform_admin().create().await
    })
    .await
}

#[laravel::test]
async fn each_page_links_to_help_for_whoever_reads_it(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let guide = User::factory().field_staff().create().await?;

    for (person, page, topic) in [
        (&admin, "/settings", "settings"),
        (&admin, "/settings/import", "data"),
        (&admin, "/departures", "departures"),
        (&guide, "/portal", "trip"),
        (&guide, "/account", "account"),
    ] {
        app.get(page)
            .acting_as(person)
            .await
            .assert_inertia()
            .equals("help", topic);
    }

    app.get("/help/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("help/Show")
        .equals("topic.title", "Settings");
    // A guide can't open the settings, so help about them would only confuse...
    app.get("/help/settings").acting_as(&guide).await.assert_not_found();
    app.get("/help")
        .acting_as(&guide)
        .await
        .assert_inertia()
        .has_count("topics", 2);

    Ok(())
}

#[laravel::test]
async fn every_company_sees_a_notice_until_it_ends(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    app.travel_to("2027-01-05T01:00:00Z".parse::<Timestamp>()?);
    let olive = member().await?;
    let guide = User::factory().field_staff().create().await?;
    let tell = async |until: &str| {
        app.post(format!("{PLATFORM}/notices"))
            .acting_as(&olive)
            .form([("body", "We're away on Sunday from 1 to 2 AM."), ("shows_until", until)])
            .await
    };
    let seen = async |count: usize| {
        app.get("/portal")
            .acting_as(&guide)
            .await
            .assert_inertia()
            .has_count("notices", count);
    };

    tell("2027-01-05T08:59").await.assert_invalid(&["shows_until"]);
    tell("2027-01-05T10:00").await.assert_valid(&[]);
    seen(1).await;
    // Nobody who isn't signed in...
    app.get("/login").await.assert_inertia().has_count("notices", 0);

    app.travel_to("2027-01-05T02:00:01Z".parse::<Timestamp>()?);
    seen(0).await;

    tell("2027-01-06T10:00").await.assert_valid(&[]);
    let notice = Notice::query().order_by(Notice::id.desc()).first_or_fail().await?;
    app.delete(format!("{PLATFORM}/notices/{}", notice.id))
        .acting_as(&olive)
        .await
        .assert_redirect();
    seen(0).await;
    let actions: Vec<AuditAction> = AuditLog::query()
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(
        actions,
        [
            AuditAction::NoticeAdded,
            AuditAction::NoticeAdded,
            AuditAction::NoticeRemoved
        ]
    );

    Ok(())
}

#[laravel::test]
async fn a_company_can_read_a_notice_but_never_write_one(_app: Application) -> laravel::Result<()> {
    let company: Company = red_carabao().await?;
    let until = laravel::now().timestamp();
    let add = async || {
        laravel::model::create!(Notice {
            body: "Back soon",
            shows_until: until
        })
        .await
    };
    let notice = tenancy::within(Tenant::Platform, add).await?;

    tenancy::within(Tenant::Company(company.id), async || {
        assert_eq!(Notice::query().count().await?, 1);
        notice.delete().await
    })
    .await?;
    assert_eq!(Notice::query().count().await?, 1, "a company deleted a notice");
    assert!(tenancy::within(Tenant::Company(company.id), add).await.is_err());

    Ok(())
}
