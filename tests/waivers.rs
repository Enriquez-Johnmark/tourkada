use app::models::{
    AuditAction, AuditLog, Booking, Company, Departure, DepartureStatus, Guest, GuestEmail, GuestEmailKind,
    TourPackage, User, Waiver,
};
use app::testing::red_carabao;
use app::{actions, tenancy};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

const WORDS: &str = "The sea can be rough.\n\nI wear the life jacket.";

/// Every test starts on 1 January 2027. The trip leaves on 4 January.
struct Trip {
    company: Company,
    package: TourPackage,
    departure: Departure,
    booking: Booking,
    ana: Guest,
    ben: Guest,
    marco: User,
}

async fn trip(app: &Application) -> laravel::Result<Trip> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company { waiver: WORDS }).await?;
    let package = create!(TourPackage::factory().published() { needs_waiver: true }).await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        tour_package: &package,
        departs_on: date(2027, 1, 4),
        decision_on: date(2027, 1, 4),
    })
    .await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    let ana = create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "Ana",
        last_name: "Cruz",
        email: "ana@example.com",
    })
    .await?;
    let ben = create!(Guest::factory().confirmed() { booking: &booking, first_name: "Ben", last_name: "Cruz" }).await?;

    Ok(Trip {
        company,
        package,
        departure,
        booking,
        ana,
        ben,
        marco: User::factory().create().await?,
    })
}

impl Trip {
    async fn link(&self) -> laravel::Result<String> {
        tenancy::within(tenancy::Tenant::Company(self.company.id), async || {
            actions::waivers::sign_url(&self.booking).await
        })
        .await
    }

    async fn sign(&self, app: &Application, guests: &[u64]) -> laravel::Result<TestResponse> {
        Ok(app
            .post(self.link().await?)
            .json(json!({ "guests": guests, "name": "Ana Cruz", "agreed": true, "words": WORDS }))
            .await)
    }

    async fn page(&self, app: &Application, path: &str) -> TestResponse {
        app.get(path).acting_as(&self.marco).await
    }
}

#[laravel::test]
async fn guests_sign_with_the_link_and_the_lists_show_who_has_not(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let link = trip.link().await?;
    let bare = link.split('?').next().unwrap();
    app.get(bare).await.assert_forbidden();
    app.post(bare).json(json!({})).await.assert_forbidden();

    app.get(&link)
        .await
        .assert_inertia()
        .component("public/Waiver")
        .equals("words", WORDS)
        .has_count("guests", 2)
        .equals("guests.0.name", "Ana Cruz")
        .equals("guests.0.signed_at", Value::Null);
    trip.sign(&app, &[trip.ana.id]).await?.assert_redirect_to(&link);

    let waiver = Waiver::query().first_or_fail().await?;
    assert_eq!(
        (waiver.guest_id, waiver.signed_by.as_deref(), waiver.body.as_str()),
        (trip.ana.id, Some("Ana Cruz"), WORDS)
    );

    let guests = format!("/departures/{}/guests", trip.departure.id);
    trip.page(&app, &guests)
        .await
        .assert_inertia()
        .equals("bookings.0.guests.0.waiver", "signed")
        .equals("bookings.0.guests.1.waiver", "missing");
    let list = trip.page(&app, &format!("{guests}/export")).await.text();
    assert!(list.contains("Signed") && list.contains("Not signed"));
    let check_in = format!("/departures/{}/check-in", trip.departure.id);
    trip.page(&app, &check_in)
        .await
        .assert_inertia()
        .equals("bookings.0.guests.1.waiver", "missing")
        .satisfies("bookings.0.waiver_url", |url: String| url == link);

    // Signing for the guest who did already changes nothing...
    trip.sign(&app, &[trip.ana.id]).await?.assert_invalid(&["guests"]);
    trip.sign(&app, &[trip.ana.id, trip.ben.id]).await?.assert_redirect();
    assert_eq!(Waiver::query().count().await?, 2);
    trip.page(&app, &check_in)
        .await
        .assert_inertia()
        .equals("bookings.0.waiver_url", Value::Null);

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::WaiverSigned);
    assert_eq!(entry.after.unwrap(), json!({ "guests": 1 }));

    Ok(())
}

#[laravel::test]
async fn a_signed_waiver_keeps_its_words(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.sign(&app, &[trip.ana.id]).await?.assert_redirect();
    let mut company = trip.company.clone();
    update!(company { waiver: "Other words." }).await?;

    // Ben had the old words on his screen...
    trip.sign(&app, &[trip.ben.id]).await?.assert_invalid(&["status"]);

    trip.page(&app, &format!("/bookings/{}", trip.booking.id))
        .await
        .assert_inertia()
        .has_count("waivers", 1)
        .equals("waivers.0.guest", "Ana Cruz")
        .equals("waivers.0.body", WORDS);

    Ok(())
}

#[laravel::test]
async fn only_guests_who_come_along_can_sign(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let link = trip.link().await?;
    let nameless = create!(Guest::factory().confirmed() {
        booking: &trip.booking,
        first_name: None::<String>,
        last_name: None::<String>,
    })
    .await?;
    let gone = create!(Guest::factory().cancelled() { booking: &trip.booking }).await?;
    let stranger = Guest::factory().confirmed().create().await?;

    for id in [nameless.id, gone.id, stranger.id] {
        trip.sign(&app, &[id]).await?.assert_invalid(&["guests"]);
    }

    app.post(&link)
        .json(json!({ "guests": [trip.ana.id], "name": "Ana Cruz", "agreed": false, "words": WORDS }))
        .await
        .assert_invalid(&["agreed"]);

    app.travel_to("2027-01-05T01:00:00Z".parse::<Timestamp>()?);
    trip.sign(&app, &[trip.ana.id]).await?.assert_invalid(&["status"]);
    app.get(&link)
        .await
        .assert_inertia()
        .equals("is_open", false)
        .has_count("guests", 0);
    assert_eq!(Waiver::query().count().await?, 0);

    // A package that needs none has no page...
    let mut package = trip.package.clone();
    update!(package { needs_waiver: false }).await?;
    app.get(&link).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn emails_ask_until_everyone_signed(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let asks = async || {
        let mut email =
            create!(GuestEmail::factory() { booking: &trip.booking, kind: GuestEmailKind::Reminder }).await?;
        email
            .load(GuestEmail::booking.with((
                Booking::guests,
                Booking::payments,
                Booking::departure.with(Departure::tour_package),
            )))
            .await?;

        tenancy::within(tenancy::Tenant::Company(trip.company.id), async || {
            Ok(app::mail::GuestMail::about(&email, None).await?.waiver_url.is_some())
        })
        .await
    };

    assert!(asks().await?);
    trip.sign(&app, &[trip.ana.id]).await?.assert_redirect();
    assert!(asks().await?);
    trip.sign(&app, &[trip.ben.id]).await?.assert_redirect();
    assert!(!asks().await?);

    Ok(())
}

#[laravel::test]
async fn a_deleted_guest_leaves_no_name_on_the_waiver(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    trip.sign(&app, &[trip.ana.id, trip.ben.id]).await?.assert_redirect();
    app.travel_to("2027-02-01T01:00:00Z".parse::<Timestamp>()?);
    let admin = User::factory().admin().create().await?;

    tenancy::within(tenancy::Tenant::Company(trip.company.id), async || {
        actions::guest_details::delete(&admin, "ana@example.com").await
    })
    .await?;

    for waiver in Waiver::query().get().await? {
        assert_eq!(waiver.signed_by, None);
        assert_eq!(waiver.body, WORDS);
    }

    Ok(())
}
