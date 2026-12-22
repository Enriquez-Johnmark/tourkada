use app::jobs::{AskForReviews, SendGuestEmail};
use app::mail::{GuestMail, StaffAlert};
use app::models::{
    AuditAction, AuditLog, Booking, Departure, DepartureStatus, Guest, GuestEmail, GuestEmailKind, GuestEmailStatus,
    PackageStatus, Review, TourPackage, User,
};
use app::testing::{isla_verde, red_carabao};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde_json::{Value, json};

/// Every test starts on 10 January 2027, at 9 in the morning in the Philippines, and the trip was on the 9th.
struct Office {
    manager: User,
    package: TourPackage,
    mail: MailFake,
}

const TRIP: Date = date(2027, 1, 9);

async fn office(app: &Application) -> laravel::Result<Office> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "hello@red-carabao.test",
        asks_for_reviews: true,
    })
    .await?;
    app.travel_to("2027-01-10T01:00:00Z".parse::<Timestamp>()?);

    Ok(Office {
        manager: User::factory().create().await?,
        package: create!(TourPackage::factory().published() { title: "Bohol Day Tour", slug: "bohol" }).await?,
        mail: mail::fake(),
    })
}

impl Office {
    async fn departure(&self, day: Date, status: DepartureStatus) -> laravel::Result<Departure> {
        create!(Departure::factory().status(status) {
            tour_package: &self.package,
            departs_on: day,
            decision_on: day,
        })
        .await
    }

    /// The links in the review emails that were sent.
    fn links(&self) -> Vec<String> {
        self.mail
            .sent::<GuestMail>()
            .iter()
            .filter_map(|sent| sent.mailable().review_url.clone())
            .collect()
    }

    /// A booking of someone who came back yesterday, and the link they were sent.
    async fn guest_with_link(&self, app: &Application) -> laravel::Result<(Booking, String)> {
        let departure = self.departure(TRIP, DepartureStatus::Completed).await?;
        let booking = confirmed(&departure, Some("maya@example.com")).await?;
        app.job(AskForReviews).await.assert_succeeded();

        Ok((booking, self.links().pop().expect("a link")))
    }
}

async fn confirmed(departure: &Departure, email: Option<&str>) -> laravel::Result<Booking> {
    let booking = create!(Booking::factory() { departure: departure }).await?;
    create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "Maya",
        last_name: "Santos",
        email: email,
    })
    .await?;

    Ok(booking)
}

async fn write(app: &Application, link: &str, rating: i32, text: &str) -> TestResponse {
    app.post(link)
        .json(json!({ "rating": rating, "author": "Maya from Cebu", "body": text }))
        .await
}

async fn asked() -> laravel::Result<Vec<u64>> {
    Ok(GuestEmail::query()
        .filter(GuestEmail::kind.eq(GuestEmailKind::ReviewRequest))
        .order_by(GuestEmail::booking_id.asc())
        .get()
        .await?
        .iter()
        .map(|email| email.booking_id)
        .collect())
}

#[laravel::test]
async fn guests_who_travelled_are_asked_once(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let done = office.departure(TRIP, DepartureStatus::Completed).await?;
    let travelled = confirmed(&done, Some("maya@example.com")).await?;
    // Nobody closed this one, but the company had said that it runs...
    let open = office.departure(date(2027, 1, 8), DepartureStatus::Confirmed).await?;
    let also = confirmed(&open, Some("jose@example.com")).await?;

    // None of these has a guest who was on a trip that ended lately...
    let agent = User::factory().agent().create().await?;
    let through_agent = confirmed(&done, None).await?;
    let mut through_agent = Booking::find_or_fail(through_agent.id).await?;
    update!(through_agent { agent_id: agent.id }).await?;
    let absent = confirmed(&done, Some("absent@example.com")).await?;
    let mut guest = Guest::query().filter(Guest::booking_id.eq(absent.id)).sole().await?;
    update!(guest {
        no_show_at: laravel::now()
    })
    .await?;
    let unconfirmed = create!(Booking::factory() { departure: &done }).await?;
    create!(Guest::factory().lead().expired() { booking: &unconfirmed, email: "late@example.com" }).await?;
    for (day, status) in [
        (TRIP, DepartureStatus::Cancelled),
        (TRIP, DepartureStatus::Scheduled),
        (date(2027, 1, 10), DepartureStatus::Confirmed),
        (date(2026, 12, 20), DepartureStatus::Completed),
    ] {
        confirmed(&office.departure(day, status).await?, Some("other@example.com")).await?;
    }

    for _ in 0..2 {
        app.job(AskForReviews).await.assert_succeeded();
    }

    assert_eq!(asked().await?, [travelled.id, also.id]);
    assert_eq!(office.links().len(), 2);

    Ok(())
}

#[laravel::test]
async fn nobody_is_asked_until_an_admin_turns_it_on(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut company = app::tenancy::company().await?;
    update!(company {
        asks_for_reviews: false
    })
    .await?;
    confirmed(
        &office.departure(TRIP, DepartureStatus::Completed).await?,
        Some("maya@example.com"),
    )
    .await?;

    app.job(AskForReviews).await.assert_succeeded();

    assert!(asked().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_review_is_not_asked_for_when_it_was_written_or_the_guest_was_deleted(
    app: Application,
) -> laravel::Result<()> {
    let office = office(&app).await?;
    let company_id = app::tenancy::company().await?.id;
    let departure = office.departure(TRIP, DepartureStatus::Completed).await?;
    let written = confirmed(&departure, Some("maya@example.com")).await?;
    create!(Review::factory() { booking: &written, tour_package: &office.package }).await?;
    let mut deleted = confirmed(&departure, Some("jose@example.com")).await?;
    update!(deleted {
        guest_details_deleted_at: laravel::now()
    })
    .await?;

    for booking in [&written, &deleted] {
        let email = create!(GuestEmail::factory() {
            booking: booking,
            kind: GuestEmailKind::ReviewRequest,
            recipient: if booking.id == written.id { "maya@example.com" } else { "jose@example.com" },
        })
        .await?;
        app.job(SendGuestEmail {
            company_id,
            guest_email_id: email.id,
        })
        .await
        .assert_succeeded();
        assert_eq!(
            GuestEmail::find_or_fail(email.id).await?.status,
            GuestEmailStatus::Skipped
        );
    }

    assert!(office.links().is_empty());

    Ok(())
}

#[laravel::test]
async fn a_guest_writes_changes_and_deletes_a_review(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let (booking, link) = office.guest_with_link(&app).await?;

    // The link can be forwarded, so the page doesn't say who booked...
    let page = app.get(&link).await;
    page.assert_inertia()
        .component("public/WriteReview")
        .equals("title", "Bohol Day Tour")
        .equals("review", Value::Null);
    page.assert_dont_see("Santos").assert_dont_see("maya@");

    write(&app, &link, 4, "Go early, before the buses.")
        .await
        .assert_valid(&[]);
    app.get("/tours/bohol")
        .await
        .assert_inertia()
        .has_count("reviews", 1)
        .equals("reviews.0.author", "Maya from Cebu")
        .equals("reviews.0.body", "Go early, before the buses.")
        .equals("reviews.0.travelled_in", "2027-01-01")
        .missing("reviews.0.booking_id")
        .equals("score", json!({ "average": 4.0, "count": 1 }));

    // The office hears about it at once, without the words...
    let alerts = office.mail.queued::<StaffAlert>();
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0].mailable().subject, "New review: 4 of 5 for Bohol Day Tour");

    write(&app, &link, 2, "They forgot our lunch.").await.assert_valid(&[]);
    app.get(&link)
        .await
        .assert_inertia()
        .equals("review.rating", 2)
        .equals("review.body", "They forgot our lunch.");
    assert_eq!(Review::query().count().await?, 1);
    assert_eq!(office.mail.queued::<StaffAlert>().len(), 1);

    app.delete(&link).await.assert_valid(&[]);
    assert_eq!(Review::query().count().await?, 0);

    // The history can't be deleted, so it only says what happened...
    let history = AuditLog::query()
        .filter(AuditLog::subject_id.eq(booking.id) & AuditLog::action.ne(AuditAction::GuestEmailed))
        .order_by(AuditLog::id.asc())
        .get()
        .await?;
    let actions: Vec<AuditAction> = history.iter().map(|entry| entry.action).collect();
    assert_eq!(
        actions,
        [
            AuditAction::ReviewWritten,
            AuditAction::ReviewChanged,
            AuditAction::ReviewDeleted
        ]
    );
    assert!(
        history
            .iter()
            .all(|entry| entry.actor_name.as_deref() == Some("The customer"))
    );
    assert_eq!(history[1].after, Some(json!({ "rating": 2 })));

    Ok(())
}

#[laravel::test]
async fn a_review_needs_the_link_of_a_guest_who_travelled(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    isla_verde("owner@isla-verde.test").await?;
    let (mut booking, link) = office.guest_with_link(&app).await?;
    let other = confirmed(
        &office.departure(TRIP, DepartureStatus::Completed).await?,
        Some("jose@example.com"),
    )
    .await?;

    for changed in [
        link.replace(&format!("/reviews/{}", booking.id), &format!("/reviews/{}", other.id)),
        link.replace("red-carabao", "isla-verde"),
        format!("/reviews/{}", booking.id),
    ] {
        assert_ne!(changed, link);
        assert!(app.get(&changed).await.status().is_client_error(), "{changed}");
        assert!(write(&app, &changed, 1, "Not mine").await.status().is_client_error());
    }

    // Whoever asked us to forget them, or turns out not to have been there, has nothing to review...
    update!(booking {
        guest_details_deleted_at: laravel::now()
    })
    .await?;
    app.get(&link).await.assert_not_found();
    write(&app, &link, 5, "Hello").await.assert_not_found();
    update!(booking {
        guest_details_deleted_at: None::<Timestamp>
    })
    .await?;
    let mut guest = Guest::query().filter(Guest::booking_id.eq(booking.id)).sole().await?;
    update!(guest {
        no_show_at: laravel::now()
    })
    .await?;
    write(&app, &link, 5, "Hello").await.assert_not_found();
    update!(guest {
        no_show_at: None::<Timestamp>
    })
    .await?;
    app.get(&link).await.assert_ok();

    app.travel(61.days());
    app.get(&link).await.assert_forbidden();
    let written = Review::query()
        .filter(Review::booking_id.is_in([booking.id, other.id]))
        .count()
        .await?;
    assert_eq!(written, 0);

    Ok(())
}

#[laravel::test]
async fn a_review_needs_stars_and_a_name_and_only_some_changes_an_hour(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let (_, link) = office.guest_with_link(&app).await?;

    app.post(&link)
        .json(json!({ "rating": null, "author": "", "body": "" }))
        .await
        .assert_invalid(&["rating", "author"]);
    write(&app, &link, 6, "").await.assert_invalid(&["rating"]);
    write(&app, &link, 0, "").await.assert_invalid(&["rating"]);

    for _ in 0..10 {
        write(&app, &link, 5, "").await.assert_valid(&[]);
    }
    write(&app, &link, 5, "").await.assert_invalid(&["status"]);
    // Stars without words count, and a page that shows words leaves them out...
    app.get("/tours/bohol")
        .await
        .assert_inertia()
        .has_count("reviews", 0)
        .equals("score.count", 1);

    Ok(())
}

#[laravel::test]
async fn a_manager_replies_and_takes_a_review_off_the_site(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let departure = office.departure(TRIP, DepartureStatus::Completed).await?;
    let bad = create!(Review::factory() {
        booking: confirmed(&departure, None).await?,
        tour_package: &office.package,
        rating: 1,
        body: "Call me on 0917 555 0100",
    })
    .await?;
    create!(Review::factory() {
        booking: confirmed(&departure, None).await?,
        tour_package: &office.package,
        rating: 5,
    })
    .await?;
    let page = format!("/guest-reviews/{}", bad.id);

    app.put(&page)
        .acting_as(&office.manager)
        .json(json!({ "reply": "We are sorry. Please write to us." }))
        .await
        .assert_valid(&[]);
    app.get("/reviews")
        .await
        .assert_inertia()
        .equals("reviews.data.1.reply", "We are sorry. Please write to us.")
        .equals("score.average", 3.0)
        .equals("ratings", json!([1, 0, 0, 0, 1]));
    app.get("/guest-reviews?show=unanswered")
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .has_count("reviews.data", 1);

    // A low rating is no reason...
    for because in [Value::Null, json!("low_rating")] {
        app.post(format!("{page}/hiding"))
            .acting_as(&office.manager)
            .json(json!({ "because": because }))
            .await
            .assert_invalid(&["because"]);
    }
    app.post(format!("{page}/hiding"))
        .acting_as(&office.manager)
        .json(json!({ "because": "private_details" }))
        .await
        .assert_valid(&[]);
    app.get("/reviews")
        .await
        .assert_dont_see("0917 555 0100")
        .assert_inertia()
        .has_count("reviews.data", 1)
        .equals("score.average", 5.0);
    app.get("/tours/bohol").await.assert_dont_see("0917 555 0100");
    app.get("/").await.assert_dont_see("0917 555 0100");
    app.get("/guest-reviews?show=hidden")
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .has_count("reviews.data", 1)
        .equals("reviews.data.0.hidden_because", "private_details");

    app.delete(format!("{page}/hiding"))
        .acting_as(&office.manager)
        .await
        .assert_valid(&[]);
    app.put(&page)
        .acting_as(&office.manager)
        .json(json!({ "reply": "" }))
        .await
        .assert_valid(&[]);
    app.get("/reviews")
        .await
        .assert_inertia()
        .has_count("reviews.data", 2)
        .equals("reviews.data.1.reply", Value::Null);

    let actions: Vec<AuditAction> = AuditLog::query()
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(
        actions,
        [
            AuditAction::ReviewAnswered,
            AuditAction::ReviewHidden,
            AuditAction::ReviewShown,
            AuditAction::ReviewAnswerRemoved,
        ]
    );

    Ok(())
}

#[laravel::test]
async fn visitors_see_the_newest_reviews_and_the_average(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let old =
        create!(TourPackage::factory() { title: "Old Tour", slug: "old", status: PackageStatus::Archived }).await?;
    let coming = office.departure(date(2027, 2, 1), DepartureStatus::Scheduled).await?;
    let departure = office.departure(TRIP, DepartureStatus::Completed).await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("score", Value::Null)
        .equals("tours.0.score", Value::Null)
        .equals("site.has.reviews", false);
    app.get("/reviews").await.assert_inertia().has_count("reviews.data", 0);

    for (package, rating) in [
        (&office.package, 5),
        (&office.package, 5),
        (&office.package, 4),
        (&old, 1),
    ] {
        create!(Review::factory() {
            booking: confirmed(&departure, None).await?,
            tour_package: package,
            rating: rating,
        })
        .await?;
    }
    assert!(coming.id > 0);

    // 14 stars from 3 guests, and one bad trip that isn't sold any more...
    app.get("/")
        .await
        .assert_inertia()
        .equals("tours.0.score", json!({ "average": 4.7, "count": 3 }))
        .equals("score", json!({ "average": 3.8, "count": 4 }))
        .equals("site.has.reviews", true)
        .has_count("reviews", 3)
        .equals("reviews.0.rating", 1)
        .equals("reviews.0.trip", json!({ "title": "Old Tour", "slug": null }));
    app.get("/reviews?trip=bohol")
        .await
        .assert_inertia()
        .has_count("reviews.data", 3)
        .equals("trip.title", "Bohol Day Tour")
        .equals("ratings", json!([2, 1, 0, 0, 0]));
    app.get("/reviews?trip=old").await.assert_not_found();
    app.get("/tours/bohol")
        .await
        .assert_see("AggregateRating")
        .assert_see("4.7");

    Ok(())
}

#[laravel::test]
async fn reviews_stay_with_their_own_company(app: Application) -> laravel::Result<()> {
    let _office = office(&app).await?;
    isla_verde("owner@isla-verde.test").await?;

    app.get("/reviews")
        .await
        .assert_dont_see("Isla Verde")
        .assert_inertia()
        .has_count("reviews.data", 0)
        .equals("score", Value::Null);
    app.get("http://isla-verde.tourkada.test/reviews")
        .await
        .assert_see("Isla Verde Traveller")
        .assert_inertia()
        .equals("score.count", 1);

    Ok(())
}
