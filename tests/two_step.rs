use std::cell::RefCell;

use app::actions::two_step::{code_at, qr_code, setup_key, step_at};
use app::models::{AuditAction, AuditLog, User};
use app::tenancy::{self, Tenant};
use app::testing::{isla_verde, red_carabao, sign_in};
use laravel::auth::RememberToken;
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

/// The code the person's app shows now.
fn code_for(user: &User) -> laravel::Result<String> {
    let secret = user.two_step_secret.as_ref().or_abort(404)?;

    code_at(secret, step_at(laravel::now().timestamp()))
}

async fn enter_password(app: &Application, user: &User) -> TestResponse {
    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "true"),
        ])
        .await
}

async fn enter_code(app: &Application, after: &TestResponse, code: &str) -> TestResponse {
    app.post("/two-step")
        .with_cookies_from(after)
        .form([("code", code)])
        .await
}

async fn recorded(action: AuditAction) -> laravel::Result<u64> {
    AuditLog::query().filter(AuditLog::action.eq(action)).count().await
}

#[laravel::test]
fn codes_match_the_published_examples(_app: Application) -> laravel::Result<()> {
    // RFC 6238, appendix B, with the last six of its eight digits...
    for (second, code) in [
        (59, "287082"),
        (1_111_111_109, "081804"),
        (1_111_111_111, "050471"),
        (1_234_567_890, "005924"),
        (2_000_000_000, "279037"),
    ] {
        assert_eq!(code_at("12345678901234567890", second / 30)?, code);
    }

    // RFC 4648, section 10...
    for (text, key) in [
        ("f", "MY"),
        ("fo", "MZXQ"),
        ("foo", "MZXW6"),
        ("foob", "MZXW6YQ"),
        ("fooba", "MZXW6YTB"),
        ("foobar", "MZXW6YTBOI"),
    ] {
        assert_eq!(setup_key(text), key);
    }

    assert!(qr_code("12345678901234567890", "Isla & Verde", "ana@example.com")?.contains("<svg"));

    Ok(())
}

#[laravel::test]
async fn a_password_alone_signs_nobody_in(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;

    app.post("/two-step")
        .form([("code", code_for(&ana)?)])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let asked = enter_password(&app, &ana).await;
    asked.assert_redirect_to("/two-step").assert_guest();
    app.get("/staff")
        .with_cookies_from(&asked)
        .await
        .assert_redirect_to("/login");

    enter_code(&app, &asked, "000000")
        .await
        .assert_invalid(&["code"])
        .assert_guest();
    let signed_in = enter_code(&app, &asked, &code_for(&ana)?).await;
    signed_in.assert_authenticated_as(&ana);
    app.get("/staff").with_cookies_from(&signed_in).await.assert_ok();

    assert_eq!(recorded(AuditAction::TwoStepAsked).await?, 1);
    assert_eq!(recorded(AuditAction::TwoStepFailed).await?, 1);
    assert_eq!(recorded(AuditAction::LoggedIn).await?, 1);

    Ok(())
}

#[laravel::test]
async fn people_arrive_where_they_were_going(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let sent_away = app.get("/audit-log").await;

    let asked = app
        .post("/login")
        .with_cookies_from(&sent_away)
        .form([("email", ana.email.as_str()), ("password", "password")])
        .await;

    enter_code(&app, &asked, &code_for(&ana)?)
        .await
        .assert_redirect_to("/audit-log");

    Ok(())
}

#[laravel::test]
async fn a_code_works_once(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let code = code_for(&ana)?;

    let asked = enter_password(&app, &ana).await;
    enter_code(&app, &asked, &code).await.assert_authenticated_as(&ana);

    let asked = enter_password(&app, &ana).await;
    enter_code(&app, &asked, &code)
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    app.travel(30.seconds());
    enter_code(&app, &asked, &code_for(&ana)?)
        .await
        .assert_authenticated_as(&ana);

    Ok(())
}

#[laravel::test]
async fn wrong_codes_are_limited_and_an_answer_cannot_wait_forever(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let asked = enter_password(&app, &ana).await;

    app.travel(11.minutes());
    enter_code(&app, &asked, &code_for(&ana)?)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let asked = enter_password(&app, &ana).await;

    for _ in 0..5 {
        enter_code(&app, &asked, "000000").await.assert_invalid(&["code"]);
    }

    enter_code(&app, &asked, &code_for(&ana)?)
        .await
        .assert_invalid_messages(&[("code", "Too many")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_skip_setting_it_up(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().without_two_step().create().await?;
    let signed_in = enter_password(&app, &ana).await;
    signed_in.assert_authenticated_as(&ana);

    for path in ["/portal", "/staff", "/packages", "/account"] {
        app.get(path)
            .with_cookies_from(&signed_in)
            .await
            .assert_redirect_to("/account/two-step");
    }

    app.post("/packages")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/account/two-step");

    // A Manager may choose...
    let marco = User::factory().create().await?;
    app.get("/packages").acting_as(&marco).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn setting_it_up_takes_a_first_code_and_signs_out_other_devices(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let marco = User::factory().create().await?;
    let laptop = enter_password(&app, &marco).await;
    let phone = enter_password(&app, &marco).await;

    let shown = RefCell::new(String::new());
    app.get("/account/two-step")
        .with_cookies_from(&laptop)
        .await
        .assert_inertia()
        .satisfies("setup.key", |key: String| {
            shown.replace(key);
            true
        });
    let key = shown.into_inner();
    let send = async |code: String| {
        app.post("/account/two-step")
            .with_cookies_from(&laptop)
            .form([("code", code)])
            .await
    };

    send("000000".to_owned()).await.assert_invalid(&["code"]);
    assert!(!User::find_or_fail(marco.id).await?.has_two_step());

    // Opening the page again shows the same key, so an app that already scanned it still works...
    app.get("/account/two-step")
        .with_cookies_from(&laptop)
        .await
        .assert_inertia()
        .equals("setup.key", key.clone());

    let secret = letters_of(&key);
    let turned_on = send(code_at(&secret, step_at(laravel::now().timestamp()))?).await;
    turned_on.assert_redirect_to("/account/two-step");
    app.get("/account/two-step")
        .with_cookies_from(&turned_on)
        .await
        .assert_inertia()
        .equals("codes_left", 8)
        .equals("setup", json!(null));
    app.get("/packages")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

/// Turn a setup key back into the secret, as an authenticator app does.
fn letters_of(key: &str) -> String {
    let bits: Vec<u8> = key
        .bytes()
        .flat_map(|letter| {
            let value = if letter.is_ascii_uppercase() {
                letter - b'A'
            } else {
                letter - b'2' + 26
            };

            (0..5).rev().map(move |bit| (value >> bit) & 1)
        })
        .collect();

    bits.as_chunks::<8>()
        .0
        .iter()
        .map(|byte| char::from(byte.iter().fold(0, |sum, bit| sum << 1 | bit)))
        .collect()
}

#[laravel::test]
async fn each_recovery_code_works_once(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory()
        .admin()
        .state(|user, _| user.recovery_codes(vec!["ABCDE23456".to_owned(), "FGHJK23456".to_owned()]))
        .create()
        .await?;

    let asked = enter_password(&app, &ana).await;
    enter_code(&app, &asked, "abcde-23456")
        .await
        .assert_authenticated_as(&ana);

    let asked = enter_password(&app, &ana).await;
    enter_code(&app, &asked, "ABCDE23456")
        .await
        .assert_invalid(&["code"])
        .assert_guest();
    assert_eq!(recorded(AuditAction::RecoveryCodeUsed).await?, 1);

    // New codes replace the old ones, and need the password...
    let renew = async |password: &str| {
        app.post("/account/recovery-codes")
            .form([("current_password", password)])
            .acting_as(&ana)
            .await
    };
    renew("wrong").await.assert_invalid(&["current_password"]);
    renew("password").await.assert_redirect_to("/account/two-step");
    enter_code(&app, &asked, "FGHJK23456")
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn only_people_who_may_do_without_it_turn_it_off(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let marco = User::factory().with_two_step().create().await?;
    let turn_off = async |user: &User, password: &str| {
        app.delete("/account/two-step")
            .form([("current_password", password)])
            .acting_as(user)
            .await
    };

    turn_off(&ana, "password").await.assert_invalid(&["current_password"]);
    turn_off(&marco, "wrong").await.assert_invalid(&["current_password"]);
    assert!(User::find_or_fail(marco.id).await?.has_two_step());

    turn_off(&marco, "password")
        .await
        .assert_redirect_to("/account/two-step");
    assert!(!User::find_or_fail(marco.id).await?.has_two_step());
    assert!(User::find_or_fail(ana.id).await?.has_two_step());

    Ok(())
}

#[laravel::test]
async fn another_admin_resets_it_for_someone_who_lost_their_phone(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let bea = User::factory().admin().create().await?;
    let session = sign_in(&app, &bea).await?;
    let reset = async |user: &User| app.delete(format!("/staff/{}/two-step", user.id)).acting_as(&ana).await;

    reset(&ana).await.assert_invalid(&["staff"]);
    reset(&bea).await.assert_redirect();

    let bea = User::find_or_fail(bea.id).await?;
    assert!(!bea.has_two_step());
    app.get("/packages")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::StaffTwoStepReset))
        .first_or_fail()
        .await?;
    assert_eq!((entry.actor_id, entry.subject_id), (Some(ana.id), Some(bea.id)));

    // She signs in with her password and has to set it up again...
    let signed_in = enter_password(&app, &bea).await;
    app.get("/packages")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/account/two-step");

    Ok(())
}

#[laravel::test]
async fn a_started_sign_in_is_worthless_at_another_company(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    isla_verde(&ana.email).await?;
    let asked = enter_password(&app, &ana).await;

    app.post("http://isla-verde.tourkada.test/two-step")
        .with_cookies_from(&asked)
        .form([("code", code_for(&ana)?)])
        .await
        .assert_redirect_to("http://isla-verde.tourkada.test/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_server_can_reset_it_for_the_tourkada_team(app: Application) -> laravel::Result<()> {
    let owner = tenancy::within(Tenant::Platform, async || {
        User::factory().platform_admin().create().await
    })
    .await?;
    let mut remembered = owner.clone();
    update!(remembered {
        remember_token: RememberToken::from("remembered")
    })
    .await?;
    let question = "What is their email address?";

    app.command("platform:reset-two-step")
        .expects_question(question, "nobody@example.com")
        .await
        .assert_failed();
    app.command("platform:reset-two-step")
        .expects_question(question, owner.email.as_str())
        .await
        .assert_successful();

    let owner = User::find_or_fail(owner.id).await?;
    assert!(!owner.has_two_step());
    // A "keep me signed in" cookie would skip the password...
    assert!(owner.remember_token.is_none());

    Ok(())
}
