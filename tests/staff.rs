use app::mail::{PasswordLink, StaffInvitation};
use app::models::{Role, User};
use app::tenancy;
use laravel::mail;
use laravel::testing::prelude::*;

const NEW_PASSWORD: [(&str, &str); 2] = [
    ("password", "a-much-longer-password"),
    ("password_confirmation", "a-much-longer-password"),
];

#[laravel::test]
async fn an_invited_person_chooses_a_password_and_can_use_the_link_once(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;

    app.post("/staff")
        .form([("name", "Liza"), ("email", "Liza@Example.com"), ("role", "manager")])
        .acting_as(&admin)
        .await
        .assert_redirect_to("/staff");

    let url = mail.queued::<StaffInvitation>()[0].mailable().url.clone();
    let liza = User::query()
        .filter(User::email.eq("liza@example.com"))
        .first()
        .await?
        .unwrap();
    assert!(!liza.is_active());

    app.get(&url)
        .await
        .assert_inertia()
        .component("auth/AcceptInvitation")
        .equals("email", "liza@example.com")
        .equals("site.name", "Red Carabao");
    app.get(url.replace(&format!("/{}/", liza.id), &format!("/{}/", admin.id)))
        .await
        .assert_forbidden();

    app.post(&url)
        .form(NEW_PASSWORD)
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&liza);
    app.get(&url).await.assert_forbidden();
    app.post(&url).form(NEW_PASSWORD).await.assert_forbidden();

    app.assert_database_has("audit_logs", json!({ "action": "staff_invited", "actor_id": admin.id }))
        .await;
    app.assert_database_has(
        "audit_logs",
        json!({ "action": "invitation_accepted", "actor_id": liza.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_invitation_expires_after_three_days(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let user = User::factory().invited().create().await?;
    let url = StaffInvitation::new(&tenancy::company().await?, &user)?.url;

    app.travel(71.hours());
    app.get(&url).await.assert_ok();

    app.travel(2.hours());
    app.get(&url).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn correcting_an_address_or_resending_cancels_the_earlier_link(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let user = User::factory().invited().create().await?;
    let first = StaffInvitation::new(&tenancy::company().await?, &user)?.url;

    app.put(format!("/staff/{}", user.id))
        .form([("name", "Liza"), ("email", "right@example.com"), ("role", "manager")])
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.get(&first).await.assert_forbidden();

    app.post(format!("/staff/{}/invitation", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let second = mail.queued::<StaffInvitation>()[0].mailable().url.clone();
    app.get(&second).await.assert_ok();

    app.post(format!("/staff/{}/suspension", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.get(&second).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn suspending_or_signing_someone_out_ends_their_open_session(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;

    for path in ["suspension", "sessions"] {
        let user = User::factory().create().await?;
        let signed_in = app
            .post("/login")
            .form([
                ("email", user.email.as_str()),
                ("password", "password"),
                ("remember", "true"),
            ])
            .await;
        app.get("/packages").with_cookies_from(&signed_in).await.assert_ok();

        let url = format!("/staff/{}/{path}", user.id);
        let request = if path == "sessions" {
            app.delete(&url)
        } else {
            app.post(&url)
        };
        request.acting_as(&admin).await.assert_redirect();

        app.get("/packages")
            .with_cookies_from(&signed_in)
            .await
            .assert_redirect_to("/login")
            .assert_guest();
    }

    Ok(())
}

#[laravel::test]
async fn a_reinstated_person_can_sign_in_again(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let user = User::factory().suspended().create().await?;

    app.delete(format!("/staff/{}/suspension", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_remove_their_own_access(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    User::factory().admin().create().await?;
    let path = format!("/staff/{}", admin.id);

    app.put(&path)
        .form([
            ("name", admin.name.as_str()),
            ("email", admin.email.as_str()),
            ("role", "manager"),
        ])
        .acting_as(&admin)
        .await
        .assert_invalid(&["role"]);
    app.post(format!("{path}/suspension"))
        .acting_as(&admin)
        .await
        .assert_invalid(&["staff"]);
    app.delete(&path).acting_as(&admin).await.assert_invalid(&["staff"]);

    let admin = User::find_or_fail(admin.id).await?;
    assert!(admin.is_active() && admin.role == Role::Admin);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_remove_another_admin_and_the_history_stays(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let other = User::factory().admin().create().await?;

    app.delete(format!("/staff/{}", other.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/staff");

    app.assert_model_missing(&other).await;
    app.assert_database_has(
        "audit_logs",
        json!({ "action": "staff_deleted", "subject_id": other.id, "subject_label": other.name }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn managers_and_field_staff_cannot_change_staff(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let target = User::factory().create().await?;
    let path = format!("/staff/{}", target.id);

    for user in [
        User::factory().create().await?,
        User::factory().field_staff().create().await?,
    ] {
        app.post("/staff")
            .form([("name", "X"), ("email", "x@example.com"), ("role", "admin")])
            .acting_as(&user)
            .await
            .assert_forbidden();
        app.put(&path)
            .form([("name", "X"), ("email", "x@example.com"), ("role", "admin")])
            .acting_as(&user)
            .await
            .assert_forbidden();
        app.delete(&path).acting_as(&user).await.assert_forbidden();

        for action in ["suspension", "invitation", "password-reset"] {
            app.post(format!("{path}/{action}"))
                .acting_as(&user)
                .await
                .assert_forbidden();
        }

        app.delete(format!("{path}/sessions"))
            .acting_as(&user)
            .await
            .assert_forbidden();
    }

    app.assert_database_missing("users", json!({ "email": "x@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_make_someone_a_platform_admin(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    let form = [("name", "X"), ("email", "x@example.com"), ("role", "platform_admin")];
    app.post("/staff")
        .form(form)
        .acting_as(&admin)
        .await
        .assert_invalid(&["role"]);
    app.put(format!("/staff/{}", user.id))
        .form(form)
        .acting_as(&admin)
        .await
        .assert_invalid(&["role"]);

    Ok(())
}

#[laravel::test]
async fn an_email_address_belongs_to_one_person(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.post("/staff")
        .form([("name", "X"), ("email", user.email.as_str()), ("role", "manager")])
        .acting_as(&admin)
        .await
        .assert_invalid(&["email"]);

    app.put(format!("/staff/{}", user.id))
        .form([("name", "Renamed"), ("email", user.email.as_str()), ("role", "manager")])
        .acting_as(&admin)
        .await
        .assert_valid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn an_admin_sends_a_password_link_without_seeing_a_password(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.post(format!("/staff/{}/password-reset", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    mail.assert_queued_to::<PasswordLink>(&user);

    app.get(format!("/staff/{}/edit", user.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has("member.email")
        .missing("member.password")
        .missing("member.remember_token")
        .missing("member.access_version");

    Ok(())
}
