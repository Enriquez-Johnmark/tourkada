use app::actions::news;
use app::jobs::SendNews;
use app::mail::{ConfirmNews, News};
use app::models::{AuditAction, AuditLog, Company, Newsletter, Subscriber, TourPackage, User};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{mail, queue};
use serde_json::Value;

async fn company() -> laravel::Result<Company> {
    let mut company = red_carabao().await?;
    update!(company {
        sends_news: true,
        address: "12 Rizal Street\nTagbilaran City",
    })
    .await?;

    Ok(company)
}

async fn ask(app: &Application, email: &str) -> TestResponse {
    app.post("/news").form([("email", email)]).await
}

async fn history() -> laravel::Result<Vec<AuditAction>> {
    Ok(AuditLog::query()
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.action)
        .collect())
}

#[laravel::test]
async fn nobody_gets_news_without_having_said_yes(app: Application) -> laravel::Result<()> {
    let company = company().await?;
    let manager = User::factory().create().await?;
    let newsletter = Newsletter::factory().create().await?;
    let mail = mail::fake();
    let queue = queue::fake();

    ask(&app, "Maya@Example.com").await.assert_redirect_to("/news");
    mail.assert_queued_to::<ConfirmNews>("maya@example.com");
    let maya = Subscriber::query().sole().await?;
    let link = ConfirmNews::to(&maya).await?.url;

    // Someone may have typed a stranger's address, so asking is not enough...
    let send = format!("/newsletters/{}/sending", newsletter.id);
    app.post(&send).acting_as(&manager).await.assert_invalid(&["status"]);
    assert!(news::prepare(newsletter.id, maya.id).await?.is_none());

    // ...and neither is a program that opens every link in an email.
    app.get(&link).await.assert_inertia().equals("is_confirmed", false);
    app.get(link.replace("signature=", "signature=0"))
        .await
        .assert_forbidden();
    assert!(Subscriber::query().sole().await?.confirmed_at.is_none());

    app.post(&link).await.assert_redirect();
    app.get(&link).await.assert_inertia().equals("is_confirmed", true);

    app.post(&send).acting_as(&manager).await.assert_redirect();
    queue.assert_pushed_where::<SendNews>(|job| {
        (job.company_id, job.newsletter_id, job.subscriber_id) == (company.id, newsletter.id, maya.id)
    });
    assert_eq!(Newsletter::query().sole().await?.recipients, Some(1));
    assert_eq!(history().await?, [AuditAction::NewsJoined, AuditAction::NewsSent]);

    // It goes out once...
    app.post(&send).acting_as(&manager).await.assert_invalid(&["status"]);
    app.put(format!("/newsletters/{}", newsletter.id))
        .form([("subject", "Another"), ("body", "Text")])
        .acting_as(&manager)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn one_press_stops_the_news(app: Application) -> laravel::Result<()> {
    company().await?;
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
        base_price_centavos: 250_000,
    })
    .await?;
    let gone = TourPackage::factory().create().await?;
    let newsletter = create!(Newsletter::factory() { package_ids: vec![gone.id, package.id] }).await?;
    let (maya, leo) = (
        Subscriber::factory().create().await?,
        Subscriber::factory().create().await?,
    );
    let (address, email) = news::prepare(newsletter.id, maya.id).await?.expect("She gets the news");
    assert_eq!(address, maya.email);

    let (page, button) = email.stop_urls.clone().expect("Each email stops itself");
    let message = mail::render(email)?;
    let text = message.html().unwrap_or_default();
    assert!(text.contains("Bohol Day Tour") && text.contains("₱2,500.00") && !text.contains(&gone.title));
    assert!(text.contains("12 Rizal Street, Tagbilaran City") && text.contains("Stop these emails"));

    app.get(&page).await.assert_inertia().equals("is_confirmed", true);
    app.delete(&page).await.assert_redirect();
    app.get(&page)
        .await
        .assert_inertia()
        .equals("is_confirmed", Value::Null);
    assert!(news::prepare(newsletter.id, maya.id).await?.is_none());

    // The email program's own button has no session and no token...
    let (_, button_of_leo) = news::prepare(newsletter.id, leo.id)
        .await?
        .and_then(|(_, email)| email.stop_urls)
        .expect("He still gets it");
    app.post(&button).await.assert_no_content();
    app.post(button_of_leo.replace("signature=", "signature=0"))
        .await
        .assert_forbidden();
    assert_eq!(Subscriber::query().count().await?, 1);
    app.post(&button_of_leo)
        .form([("List-Unsubscribe", "One-Click")])
        .await
        .assert_no_content();
    assert_eq!(Subscriber::query().count().await?, 0);
    assert_eq!(history().await?, [AuditAction::NewsLeft, AuditAction::NewsLeft]);

    Ok(())
}

#[laravel::test]
async fn an_address_that_never_answers_is_forgotten(app: Application) -> laravel::Result<()> {
    company().await?;
    let mail = mail::fake();
    let maya = Subscriber::factory().create().await?;

    for _ in 0..3 {
        ask(&app, "leo@example.com").await.assert_redirect_to("/news");
    }

    // Nobody can fill a stranger's inbox, or find out who gets the news...
    ask(&app, "LEO@example.com").await.assert_invalid(&["email"]);
    ask(&app, &maya.email).await.assert_redirect_to("/news");
    mail.assert_queued_times::<ConfirmNews>(3);

    app.travel(6.days());
    news::forget_unanswered().await?;
    assert_eq!(Subscriber::query().count().await?, 2);

    app.travel(2.days());
    news::forget_unanswered().await?;
    assert_eq!(Subscriber::query().sole().await?.id, maya.id);

    Ok(())
}

#[laravel::test]
async fn a_company_without_news_never_asks(app: Application) -> laravel::Result<()> {
    red_carabao().await?;

    app.get("/news").await.assert_not_found();
    ask(&app, "maya@example.com").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_test_goes_only_to_whoever_asks(app: Application) -> laravel::Result<()> {
    company().await?;
    Subscriber::factory().count(2).create().await?;
    let manager = User::factory().create().await?;
    let newsletter = Newsletter::factory().create().await?;
    let mail = mail::fake();

    app.post(format!("/newsletters/{}/test", newsletter.id))
        .acting_as(&manager)
        .await
        .assert_redirect();
    mail.assert_queued_to::<News>(&manager.email);
    mail.assert_queued_times::<News>(1);
    assert!(Newsletter::query().sole().await?.sent_at.is_none());

    Ok(())
}
