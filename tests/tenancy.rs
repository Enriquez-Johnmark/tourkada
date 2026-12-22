use app::models::{AuditLog, Company, TourPackage, User};
use app::tenancy::{self, Tenant};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

const OTHER_SITE: &str = "http://isla-verde.tourkada.test";

struct Neighbour {
    company: Company,
    admin: User,
    package: TourPackage,
}

/// A second company, with an Admin who also works at Red Carabao under the same email address.
async fn isla_verde(email: &str) -> laravel::Result<Neighbour> {
    let company = create!(Company::factory() { name: "Isla Verde", slug: "isla-verde" }).await?;

    tenancy::within(Tenant::Company(company.id), async || {
        let admin = create!(User::factory().admin() { email: email, password: "another-password" }).await?;
        let package = create!(TourPackage::factory() { title: "Isla Verde Dive", slug: "same-address" }).await?;

        Ok(Neighbour {
            company,
            admin,
            package,
        })
    })
    .await
}

#[laravel::test]
async fn the_same_email_is_a_separate_account_at_each_company(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let other = isla_verde(&ana.email).await?;

    let sign_in = |site: &'static str, password: &'static str| {
        app.post(format!("{site}/login"))
            .form([("email", ana.email.as_str()), ("password", password)])
    };

    sign_in("", "password").await.assert_authenticated_as(&ana);
    sign_in("", "another-password").await.assert_guest();
    sign_in(OTHER_SITE, "another-password")
        .await
        .assert_authenticated_as(&other.admin);
    sign_in(OTHER_SITE, "password").await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_session_from_one_company_is_worthless_at_another(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    isla_verde("someone@example.com").await?;

    let signed_in = app
        .post("/login")
        .form([
            ("email", ana.email.as_str()),
            ("password", "password"),
            ("remember", "true"),
        ])
        .await;
    app.get("/packages").with_cookies_from(&signed_in).await.assert_ok();

    for site in [OTHER_SITE, "http://admin.tourkada.test"] {
        for path in ["/packages", "/staff", "/audit-log", "/companies", "/settings"] {
            app.get(format!("{site}{path}"))
                .with_cookies_from(&signed_in)
                .await
                .assert_redirect_to(format!("{site}/login"));
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_reach_another_companys_records(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let other = isla_verde("someone@example.com").await?;
    let staff = format!("/staff/{}", other.admin.id);
    let package = format!("/packages/{}", other.package.id);

    for path in [format!("{staff}/edit"), format!("{package}/edit")] {
        app.get(path).acting_as(&ana).await.assert_not_found();
    }

    for path in ["suspension", "invitation", "password-reset"] {
        app.post(format!("{staff}/{path}"))
            .acting_as(&ana)
            .await
            .assert_not_found();
    }

    app.delete(&staff).acting_as(&ana).await.assert_not_found();
    app.post(format!("{package}/archive"))
        .acting_as(&ana)
        .await
        .assert_not_found();
    app.get("/packages")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .has_count("packages.data", 0);
    app.get("/staff")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .has_count("staff.data", 1);

    app.assert_model_exists(&other.admin).await;

    Ok(())
}

#[laravel::test]
async fn an_invitation_or_password_link_works_only_at_its_own_company(app: Application) -> laravel::Result<()> {
    let company = app::testing::red_carabao().await?;
    let user = User::factory().invited().create().await?;
    isla_verde("someone@example.com").await?;
    let url = app::mail::StaffInvitation::new(&company, &user)?.url;

    app.get(url.replace("http://red-carabao.tourkada.test", OTHER_SITE))
        .await
        .assert_forbidden();
    app.get(&url).await.assert_ok();

    Ok(())
}

/// Nothing here filters by company, so only the database keeps the rows apart.
#[laravel::test]
async fn the_database_itself_keeps_companies_apart(_app: Application) -> laravel::Result<()> {
    let home = app::testing::red_carabao().await?;
    User::factory().admin().create().await?;
    let other = isla_verde("someone@example.com").await?;

    tenancy::within(Tenant::Company(home.id), async || {
        assert_eq!(User::query().count().await?, 1);
        assert_eq!(Company::query().count().await?, 1);
        assert!(TourPackage::find(other.package.id).await?.is_none());
        assert_eq!(
            db::query!("UPDATE tour_packages SET title = 'Stolen'").update().await?,
            0
        );
        assert_eq!(
            db::query!("DELETE FROM users WHERE id = {other.admin.id}")
                .delete()
                .await?,
            0
        );

        Ok(())
    })
    .await?;

    for statement in [
        "INSERT INTO companies (name, slug) VALUES ('Fake', 'fake')".to_owned(),
        format!(
            "INSERT INTO audit_logs (company_id, area, action, created_at) VALUES ({}, 'staff', 'x', now())",
            other.company.id
        ),
        format!("UPDATE users SET company_id = {}", other.company.id),
        "UPDATE users SET company_id = NULL, role = 'platform_admin'".to_owned(),
        "UPDATE audit_logs SET actor_name = 'x'".to_owned(),
    ] {
        let attempt = tenancy::within(Tenant::Company(home.id), async || {
            db::transaction(async |tx| tx.query(db::AssertSqlSafe(statement.clone())).statement().await).await
        })
        .await;

        let message = attempt.unwrap_err().to_string();
        assert!(
            message.contains("row-level security") || message.contains("permission denied"),
            "{message}"
        );
    }

    for tenant in [Tenant::Nobody, Tenant::Platform] {
        tenancy::within(tenant, async || {
            assert_eq!(User::query().count().await?, 0);
            assert_eq!(TourPackage::query().count().await?, 0);
            assert_eq!(AuditLog::query().count().await?, 0);

            Ok(())
        })
        .await?;
    }

    Ok(())
}

/// Fails when someone adds a table with a `company_id` and forgets to call `isolate_by_company`.
#[laravel::test]
async fn every_company_table_is_isolated(_app: Application) -> laravel::Result<()> {
    let isolated = db::query!(
        "SELECT c.relname FROM pg_class c JOIN pg_policy p ON p.polrelid = c.oid
         WHERE c.relrowsecurity AND c.relforcerowsecurity AND p.polname = 'own_company'"
    )
    .select()
    .await?;
    let isolated: Vec<String> = isolated
        .iter()
        .map(|row| row.try_get("relname"))
        .collect::<Result<_, _>>()?;
    let owned = db::query!(
        "SELECT table_name::text AS name FROM information_schema.columns
         WHERE column_name = 'company_id' AND table_schema = current_schema()"
    )
    .select()
    .await?;

    assert!(owned.len() >= 3);

    for row in &owned {
        let table: String = row.try_get("name")?;
        assert!(isolated.contains(&table), "{table} isn't isolated by company");
    }

    Ok(())
}
