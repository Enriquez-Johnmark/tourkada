use laravel::db;
use laravel::testing::prelude::*;

const PLAIN: &str = "CREATE ROLE server_setup_test LOGIN CREATEROLE";
const FROM_A_HOST: &str = "CREATE ROLE server_setup_test LOGIN CREATEROLE BYPASSRLS";

/// Tests sign in to the database as a superuser. Continue as this login instead.
async fn sign_in_as(login: &'static str) -> laravel::Result<()> {
    let database = db::default_connection()?;
    database.query(login).statement().await?;
    database
        .query("SET LOCAL SESSION AUTHORIZATION server_setup_test")
        .statement()
        .await?;

    Ok(())
}

#[laravel::test]
async fn a_login_that_skips_row_policies_stops_the_release(app: Application) -> laravel::Result<()> {
    sign_in_as(FROM_A_HOST).await?;

    app.command("platform:check")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("platform:database-login");

    Ok(())
}

#[laravel::test]
async fn a_plain_login_is_fine_but_test_settings_are_not(app: Application) -> laravel::Result<()> {
    sign_in_as(PLAIN).await?;

    app.command("platform:check")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Set APP_ENV to production.")
        .assert_error_output_missing("platform:database-login");

    Ok(())
}

#[laravel::test]
async fn the_first_login_is_only_made_for_an_empty_database(app: Application) {
    app.command("platform:database-login")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("has tables already");
}
