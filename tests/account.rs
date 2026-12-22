use app::models::{AuditAction, AuditLog, Role, User};
use app::testing::red_carabao;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const NEW_PASSWORD: &str = "a-much-longer-password";

async fn sign_in(app: &Application, user: &User, password: &str) -> TestResponse {
    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", password),
            ("remember", "1"),
        ])
        .await
}

#[laravel::test]
async fn changing_your_password_needs_the_current_one_and_signs_out_other_devices(
    app: Application,
) -> laravel::Result<()> {
    red_carabao().await?;
    let user = User::factory().create().await?;
    let laptop = sign_in(&app, &user, "password").await;
    let phone = sign_in(&app, &user, "password").await;
    let change = async |current: &str| {
        app.put("/account/password")
            .with_cookies_from(&laptop)
            .form([
                ("current_password", current),
                ("password", NEW_PASSWORD),
                ("password_confirmation", NEW_PASSWORD),
            ])
            .await
    };

    change("not-my-password").await.assert_invalid(&["current_password"]);
    app.get("/account").with_cookies_from(&phone).await.assert_ok();

    let changed = change("password").await;
    changed.assert_redirect_to("/account");
    app.get("/account").with_cookies_from(&changed).await.assert_ok();
    app.get("/account")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to("/login");

    sign_in(&app, &user, "password").await.assert_invalid(&["email"]);
    sign_in(&app, &user, NEW_PASSWORD).await.assert_redirect_to("/portal");
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq(AuditAction::PasswordChanged) & AuditLog::actor_id.eq(user.id))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn people_change_their_own_name_and_nothing_else(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let user = User::factory().field_staff().create().await?;

    app.put("/account")
        .form([("name", "Gina Reyes"), ("role", "admin"), ("email", "new@example.com")])
        .acting_as(&user)
        .await
        .assert_redirect_to("/account");

    let saved = User::find_or_fail(user.id).await?;
    assert_eq!(
        (saved.name.as_str(), saved.role, &saved.email),
        ("Gina Reyes", Role::FieldStaff, &user.email)
    );

    app.put("/account")
        .form([("name", "")])
        .acting_as(&user)
        .await
        .assert_invalid(&["name"]);

    Ok(())
}
