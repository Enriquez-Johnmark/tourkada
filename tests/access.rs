use app::mail::{PasswordLink, StaffInvitation};
use app::models::{AuditLog, User};
use app::testing::{isla_verde, red_carabao};
use laravel::db;
use laravel::mail;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const ADMIN_PAGES: [&str; 5] = ["/staff", "/staff/create", "/audit-log", "/setup", "/settings"];
/// The part of `/reset-password/{token}?email=..` that proves who asked.
fn reset_token(url: &str) -> String {
    url.split(['/', '?']).nth(4).unwrap_or_default().to_owned()
}

const PACKAGE_PAGES: [&str; 2] = ["/packages", "/packages/create"];

#[laravel::test]
async fn guests_are_sent_to_sign_in(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    for path in ["/portal"].iter().chain(&ADMIN_PAGES).chain(&PACKAGE_PAGES) {
        app.get(path).await.assert_redirect_to("/login");
    }

    Ok(())
}

#[laravel::test]
async fn each_role_opens_only_its_own_pages(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let manager = User::factory().create().await?;
    let field_staff = User::factory().field_staff().create().await?;

    for path in PACKAGE_PAGES {
        app.get(path).acting_as(&admin).await.assert_ok();
        app.get(path).acting_as(&manager).await.assert_ok();
        app.get(path).acting_as(&field_staff).await.assert_forbidden();
    }

    for path in ADMIN_PAGES {
        app.get(path).acting_as(&admin).await.assert_ok();
        app.get(path).acting_as(&manager).await.assert_forbidden();
        app.get(path).acting_as(&field_staff).await.assert_forbidden();
    }

    app.get("/portal")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Today");
    app.get("/portal")
        .acting_as(&field_staff)
        .await
        .assert_inertia()
        .component("Home");

    Ok(())
}

#[laravel::test]
async fn staff_sign_in_and_out_and_both_are_recorded(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let user = User::factory().create().await?;

    let signed_in = app
        .post("/login")
        .form([("email", user.email.to_uppercase().as_str()), ("password", "password")])
        .await;
    signed_in.assert_redirect_to("/portal").assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    for action in ["logged_in", "logged_out"] {
        app.assert_database_has(
            "audit_logs",
            json!({ "area": "access", "action": action, "actor_id": user.id, "ip_address": "127.0.0.1" }),
        )
        .await;
    }

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_refused_and_recorded_without_the_password(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "not-the-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    let entry = AuditLog::query().first().await?.expect("a failed sign-in entry");
    let stored = serde_json::to_string(&entry)?;

    assert!(stored.contains("login_failed") && stored.contains(&user.email));
    assert!(!stored.contains("not-the-password"));
    assert_eq!(entry.actor_id, None);

    Ok(())
}

#[laravel::test]
async fn repeated_guesses_are_blocked_even_with_the_right_password(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .assert_guest();
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    app.assert_database_has("audit_logs", json!({ "action": "login_throttled" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn suspended_staff_cannot_sign_in(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let user = User::factory().suspended().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid_messages(&[("email", "suspended")])
        .assert_guest();

    app.assert_database_has("audit_logs", json!({ "action": "login_blocked" }))
        .await;
    app.assert_database_missing("audit_logs", json!({ "action": "logged_in" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn staff_choose_a_new_password_from_an_emailed_link(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;
    let token = reset_token(&mail.queued::<PasswordLink>()[0].mailable().url);

    let submit = |password: &'static str| {
        app.post("/reset-password").form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", password),
            ("password_confirmation", password),
        ])
    };

    submit("too-short").await.assert_invalid(&["password"]);
    submit("a-much-longer-password").await.assert_redirect_to("/login");
    submit("another-long-password").await.assert_invalid(&["email"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "a-much-longer-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_as_a_known_one(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let message = "If that email has an account, we've sent it a link to choose a new password.";

    for email in [user.email.as_str(), "nobody@example.com"] {
        app.post("/forgot-password")
            .form([("email", email)])
            .await
            .assert_session_has("status", message);
    }

    assert_eq!(mail.queued::<PasswordLink>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn one_connection_cannot_try_many_accounts(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let user = User::factory().create().await?;
    let sign_in = async |email: &str, password: &str, last: u16| {
        app.post("/login")
            .with_ip([0x2001, 0xdb8, 0, 1, 0, 0, 0, last])
            .form([("email", email), ("password", password)])
            .await
    };

    // Someone with IPv6 can use another address each time...
    for number in 0..20 {
        sign_in(&format!("guess{number}@example.com"), "wrong", number)
            .await
            .assert_guest();
    }

    sign_in(&user.email, "password", 99)
        .await
        .assert_invalid(&["email"])
        .assert_guest();
    app.assert_database_has("audit_logs", json!({ "action": "login_throttled" }))
        .await;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn nobody_can_fill_an_inbox_with_password_links(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let mail = mail::fake();
    let user = User::factory().create().await?;

    for _ in 0..8 {
        app.post("/forgot-password")
            .form([("email", user.email.as_str())])
            .await
            .assert_valid(&[]);
        app.travel(2.minutes());
    }

    assert_eq!(mail.queued::<PasswordLink>().len(), 5);

    for _ in 0..10 {
        app.post("/forgot-password")
            .form([("email", "nobody@example.com")])
            .await;
    }

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn the_server_can_sign_everyone_out_at_once(app: Application) -> laravel::Result<()> {
    let home = red_carabao().await?;
    let user = User::factory().create().await?;
    let other = isla_verde("liza@example.com").await?;
    let invited = User::factory().invited().create().await?;
    let invitation = StaffInvitation::to(&invited).await?.url;
    let signed_in = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "true"),
        ])
        .await;
    // A customer has no account, only a session...
    db::query!("INSERT INTO sessions (id, payload, last_activity) VALUES ('a-customer', '', now())")
        .insert()
        .await?;
    let question = "Sign out all staff and customers, at every company?";

    app.command("platform:sign-everyone-out")
        .expects_confirmation(question, false)
        .await
        .assert_failed();
    app.get("/packages").with_cookies_from(&signed_in).await.assert_ok();

    app.command("platform:sign-everyone-out")
        .expects_confirmation(question, true)
        .await
        .assert_successful();
    app.get("/packages")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.get(&invitation).await.assert_forbidden();
    app.assert_database_count("sessions", 0).await;

    let admin = User::find_or_fail(other.admin.id).await?;
    assert_eq!(admin.access_version, other.admin.access_version + 1);
    for company in [home.id, other.company.id] {
        app.assert_database_has(
            "audit_logs",
            json!({ "action": "staff_signed_out", "company_id": company, "actor_id": null }),
        )
        .await;
    }

    Ok(())
}
