use app::jobs::OfferFreeSeats;
use app::mail::DatesSet;
use app::models::{AuditAction, AuditLog, DateWish, Departure, DepartureStatus, PackageStatus, TourPackage, User};
use app::testing::red_carabao;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};

/// A published trip without a date, on 1 January 2027.
async fn planned(app: &Application) -> laravel::Result<TourPackage> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    create!(TourPackage::factory().published() {
        title: "Batanes in a Week",
        slug: "batanes",
        expected_when: "April 2027",
    })
    .await
}

async fn schedule(package: &TourPackage, day: Date) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: package,
        departs_on: day,
        decision_on: day,
        capacity: 4,
        min_pax: 1,
    })
    .await
}

async fn wish(app: &Application, email: &str) -> TestResponse {
    app.post("/tours/batanes/date-wishes")
        .json(json!({ "email": email }))
        .await
}

async fn tell(app: &Application) {
    app.job(OfferFreeSeats).await.assert_succeeded();
}

fn told(mail: &MailFake) -> usize {
    mail.queued::<DatesSet>().len()
}

#[laravel::test]
async fn everyone_who_asked_hears_the_date_once(app: Application) -> laravel::Result<()> {
    let package = planned(&app).await?;
    let mail = mail::fake();

    wish(&app, "Ana@Example.com").await.assert_valid(&[]);
    wish(&app, "ana@example.com").await.assert_valid(&[]);
    wish(&app, "ben@example.com").await.assert_valid(&[]);
    assert_eq!(DateWish::query().count().await?, 2);
    app.get(format!("/packages/{}/edit", package.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_inertia()
        .equals("waiting_for_dates", 2);

    // Only dates that anyone can book count...
    let mut secret = schedule(&package, date(2027, 4, 1)).await?;
    update!(secret {
        is_private: true,
        private_code: "secret-link"
    })
    .await?;
    let mut draft = schedule(&package, date(2027, 4, 2)).await?;
    update!(draft {
        status: DepartureStatus::Draft
    })
    .await?;
    tell(&app).await;
    assert_eq!(told(&mail), 0);

    schedule(&package, date(2027, 4, 8)).await?;
    tell(&app).await;
    tell(&app).await;
    assert_eq!(told(&mail), 2);
    let sent = &mail.queued::<DatesSet>()[0];
    let html = sent.html().unwrap();
    assert!(sent.has_to("ana@example.com"));
    assert_eq!(sent.subject(), "Batanes in a Week has a date");
    assert!(
        html.contains("Thursday, April 8, 2027") && !html.contains("April 1,"),
        "{html}"
    );
    assert_eq!(DateWish::query().count().await?, 0);
    assert!(
        !format!("{:?}", AuditLog::query().get().await?).contains("example.com"),
        "addresses stay out of the audit log"
    );

    // Now there is a date to book, so nobody has to wait for one...
    wish(&app, "cely@example.com").await.assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn only_a_trip_on_the_site_takes_wishes(app: Application) -> laravel::Result<()> {
    let mut package = planned(&app).await?;

    app.post("/tours/batanes/date-wishes")
        .json(json!({ "email": "bot@example.com", "website": "https://spam.test" }))
        .await
        .assert_invalid(&["email"]);
    wish(&app, "not an address").await.assert_invalid(&["email"]);

    for number in 0..10 {
        wish(&app, &format!("guest{number}@example.com"))
            .await
            .assert_valid(&[]);
    }
    wish(&app, "one-too-many@example.com").await.assert_invalid(&["email"]);
    assert_eq!(DateWish::query().count().await?, 10);

    update!(package {
        status: PackageStatus::Draft
    })
    .await?;
    wish(&app, "ana@example.com").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_wish_is_forgotten_after_a_year(app: Application) -> laravel::Result<()> {
    planned(&app).await?;
    let mail = mail::fake();
    wish(&app, "ana@example.com").await.assert_valid(&[]);

    app.travel((24 * 364).hours());
    tell(&app).await;
    assert_eq!(DateWish::query().count().await?, 1);

    app.travel(48.hours());
    tell(&app).await;
    assert_eq!(DateWish::query().count().await?, 0);
    assert_eq!(told(&mail), 0);

    Ok(())
}

#[laravel::test]
async fn the_first_page_shows_trips_that_are_planned(app: Application) -> laravel::Result<()> {
    let package = planned(&app).await?;
    // Without a word about when, a trip without dates stays off the first page...
    create!(TourPackage::factory().published() { title: "Someday" }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("tours", 0)
        .has_count("planned", 1)
        .equals("planned.0.title", "Batanes in a Week")
        .equals("planned.0.expected_when", "April 2027");
    app.get("/?date=2027-02-01")
        .await
        .assert_inertia()
        .has_count("planned", 0);

    schedule(&package, date(2027, 4, 8)).await?;
    app.get("/")
        .await
        .assert_inertia()
        .has_count("tours", 1)
        .has_count("planned", 0);

    Ok(())
}

#[laravel::test]
async fn what_happened_is_recorded_without_names(app: Application) -> laravel::Result<()> {
    let package = planned(&app).await?;
    let _mail = mail::fake();
    wish(&app, "ana@example.com").await.assert_valid(&[]);
    schedule(&package, date(2027, 4, 8)).await?;
    tell(&app).await;

    let actions: Vec<AuditAction> = AuditLog::query()
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(actions, [AuditAction::DateWished, AuditAction::DateWishesTold]);

    Ok(())
}
