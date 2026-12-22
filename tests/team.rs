use app::mail::StaffInvitation;
use app::models::{AuditLog, Role, User};
use app::tenancy::{self, Tenant};
use app::testing::red_carabao;
use laravel::mail;
use laravel::testing::prelude::*;

const PLATFORM: &str = "http://admin.tourkada.test";

async fn member() -> laravel::Result<User> {
    tenancy::within(Tenant::Platform, async || {
        User::factory().platform_admin().create().await
    })
    .await
}

#[laravel::test]
async fn the_team_invites_a_new_member_who_belongs_to_no_company(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    red_carabao().await?;
    let olive = member().await?;
    let invite = async |role: &str| {
        app.post(format!("{PLATFORM}/staff"))
            .form([("name", "Pia"), ("email", "pia@example.com"), ("role", role)])
            .acting_as(&olive)
            .await
    };

    invite("admin").await.assert_invalid(&["role"]);
    invite("platform_admin").await.assert_redirect();

    let invitation = mail.queued::<StaffInvitation>()[0].mailable().url.clone();
    assert!(
        invitation.starts_with(&format!("{PLATFORM}/invitations/")),
        "{invitation}"
    );
    app.post(&invitation)
        .form([
            ("password", "a-much-longer-password"),
            ("password_confirmation", "a-much-longer-password"),
        ])
        .await
        .assert_authenticated();

    let pia = User::first_where(User::email.eq("pia@example.com"))
        .await?
        .or_abort(404)?;
    assert_eq!(pia.role, Role::PlatformAdmin);
    app.assert_database_has("users", json!({ "id": pia.id, "company_id": null }))
        .await;

    // Every change is in the team's own history, and in no company's...
    app.assert_database_has(
        "audit_logs",
        json!({ "company_id": null, "action": "staff_invited", "actor_id": olive.id, "subject_id": pia.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_last_team_member_cannot_be_removed(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    // A company's Admins don't count...
    User::factory().admin().create().await?;
    let olive = member().await?;
    let pia = member().await?;
    let act = async |method: &str, actor: &User, target: &User| {
        let url = format!("{PLATFORM}/staff/{}", target.id);
        let request = match method {
            "suspend" => app.post(format!("{url}/suspension")),
            _ => app.delete(url),
        };

        request.acting_as(actor).await
    };

    for method in ["suspend", "delete"] {
        act(method, &olive, &olive).await.assert_invalid(&["staff"]);
    }

    act("suspend", &olive, &pia).await.assert_redirect();
    assert!(!User::find_or_fail(pia.id).await?.is_active());

    // Pia's request was already on its way when she was suspended...
    act("delete", &pia, &olive).await;
    assert!(User::find_or_fail(olive.id).await?.is_active());

    act("delete", &olive, &pia).await.assert_redirect();
    assert_eq!(User::find(pia.id).await?.map(|user| user.id), None);
    let entries = AuditLog::query()
        .filter(AuditLog::subject_id.eq(pia.id))
        .count()
        .await?;
    assert_eq!(entries, 2);

    Ok(())
}

#[laravel::test]
async fn the_team_and_companies_never_see_each_others_staff(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let olive = member().await?;

    app.get(format!("{PLATFORM}/staff"))
        .acting_as(&olive)
        .await
        .assert_inertia()
        .has_count("staff.data", 1)
        .equals("staff.data.0.id", olive.id);
    app.get(format!("{PLATFORM}/staff/{}/edit", ana.id))
        .acting_as(&olive)
        .await
        .assert_not_found();

    app.get("/staff")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .has_count("staff.data", 1)
        .equals("staff.data.0.id", ana.id);
    app.get(format!("/staff/{}/edit", olive.id))
        .acting_as(&ana)
        .await
        .assert_not_found();

    Ok(())
}
