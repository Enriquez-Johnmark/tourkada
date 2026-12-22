use app::actions::audit;
use app::models::{AuditAction, AuditLog, User};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_filter_the_history(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    audit::access(AuditAction::LoggedIn, Some(&admin), &admin.email).await?;
    audit::event(&admin, AuditAction::StaffSignedOut, &admin).await?;

    for (path, count) in [
        ("/audit-log", 2),
        ("/audit-log?area=staff", 1),
        ("/audit-log?search=nobody-here", 0),
    ] {
        app.get(path)
            .acting_as(&admin)
            .await
            .assert_inertia()
            .component("audit/Index")
            .has_count("entries.data", count);
    }

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_to_rewrite_history(_app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    audit::access(AuditAction::LoggedIn, Some(&admin), &admin.email).await?;

    for statement in [
        "UPDATE audit_logs SET actor_name = 'Someone else'",
        "DELETE FROM audit_logs",
        // Deleting a guest only clears details, never who did what...
        "UPDATE audit_logs SET actor_name = set_config('app.forgets_guests', 'on', true)",
    ] {
        let attempt = db::transaction(async |tx| tx.query(statement).statement().await).await;

        assert!(attempt.unwrap_err().to_string().contains("append-only"));
    }

    assert_eq!(AuditLog::query().count().await?, 1);

    Ok(())
}
