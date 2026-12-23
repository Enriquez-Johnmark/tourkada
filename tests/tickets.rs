use app::models::{Booking, Departure, DepartureStatus, Guest, TourPackage, User};
use app::testing::{isla_verde, red_carabao};
use app::{actions, tenancy};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

struct Trip {
    guide: User,
    departure: Departure,
    booking: Booking,
    lead: Guest,
}

/// A trip on 1 February 2027 at 8 in the morning. Each test starts at 7, when guests gather.
async fn trip(app: &Application) -> laravel::Result<Trip> {
    red_carabao().await?;
    app.travel_to("2027-01-31T23:00:00Z".parse::<Timestamp>()?);

    let guide = User::factory().field_staff().create().await?;
    let package = create!(TourPackage::factory().published() {
        title: "Bohol, by boat; and more",
        arrival_time: "17:30",
    })
    .await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        tour_package: &package,
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
    })
    .await?;
    departure.staff().attach(&guide).await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    let lead = create!(Guest::factory().lead().confirmed() { booking: &booking, first_name: "Jose" }).await?;
    create!(Guest::factory().cancelled() { booking: &booking, first_name: "Gone" }).await?;

    Ok(Trip {
        guide,
        departure,
        booking,
        lead,
    })
}

impl Trip {
    async fn scan(&self, app: &Application, reference: &str) -> TestResponse {
        app.get(format!("/ticket-checks?reference={reference}"))
            .acting_as(&self.guide)
            .await
    }

    async fn is_refused(&self, app: &Application, reason: &str) {
        let page = self.scan(app, &self.booking.reference).await;
        page.assert_inertia()
            .equals("refusal.kind", reason)
            .equals("ticket", Value::Null);
        assert!(!page.text().contains("Jose"), "{reason} shows no guests");
    }
}

/// The ticket's link without the address of the site.
async fn link(booking: &Booking) -> laravel::Result<String> {
    let mut booking = booking.clone();
    booking.load((Booking::guests, Booking::departure)).await?;
    let company = tenancy::find_company("red-carabao").await?.unwrap();

    tenancy::within(tenancy::Tenant::Company(company.id), async || {
        actions::tickets::link(&booking).await
    })
    .await
}

#[laravel::test]
async fn a_scan_says_whether_a_ticket_is_good(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let reference = trip.booking.reference.clone();
    let page = trip.scan(&app, &reference.to_lowercase()).await;
    page.assert_inertia()
        .component("departures/TicketCheck")
        .equals("refusal", Value::Null)
        .has_count("ticket.booking.guests", 1)
        .equals("ticket.booking.guests.0.id", trip.lead.id);

    trip.scan(&app, "ZZZZZZZZ")
        .await
        .assert_inertia()
        .equals("refusal.kind", "unknown");
    let other = isla_verde("verde@example.com").await?;
    trip.scan(&app, &other.booking.reference)
        .await
        .assert_inertia()
        .equals("refusal.kind", "unknown");

    // Someone who doesn't run the trip learns nothing about it, not even its name...
    let stranger = User::factory().field_staff().create().await?;
    let page = app
        .get(format!("/ticket-checks?reference={reference}"))
        .acting_as(&stranger)
        .await;
    page.assert_inertia().equals("refusal.kind", "not_yours");
    assert!(!page.text().contains("Bohol, by boat"));

    app.travel_to("2027-01-31T10:00:00Z".parse::<Timestamp>()?);
    trip.is_refused(&app, "early").await;
    app.travel_to("2027-02-02T01:00:00Z".parse::<Timestamp>()?);
    trip.is_refused(&app, "over").await;
    app.travel_to("2027-01-31T23:00:00Z".parse::<Timestamp>()?);

    let mut lead = trip.lead.clone();
    update!(lead {
        confirmed_at: None::<Timestamp>,
        held_until: "2027-02-01T00:00:00Z".parse::<Timestamp>()?
    })
    .await?;
    trip.is_refused(&app, "unconfirmed").await;
    update!(lead {
        cancelled_at: laravel::now(),
        cancellation_fee_centavos: 0,
        cancellation_reason: "Ill"
    })
    .await?;
    trip.is_refused(&app, "cancelled").await;

    Ok(())
}

#[laravel::test]
async fn the_code_on_a_ticket_opens_the_right_page_for_everyone(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let path = format!("/tickets/{}", trip.booking.reference);

    app.get(&path)
        .await
        .assert_redirect_to(format!("/my-booking?reference={}", trip.booking.reference));
    app.get(&path)
        .acting_as(&trip.guide)
        .await
        .assert_redirect_to(format!("/ticket-checks?reference={}", trip.booking.reference));

    Ok(())
}

#[laravel::test]
async fn a_ticket_needs_its_link_and_a_confirmed_seat(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let link = link(&trip.booking).await?;
    let page = app.get(&link).await;
    page.assert_inertia()
        .component("public/Ticket")
        .equals("is_valid", true)
        .has_count("guests", 1)
        .satisfies("code", |code: String| code.contains("<svg"));

    let calendar = app.get(page_prop(&page, "calendar_url")).await;
    calendar.assert_ok();
    let text = calendar.text().replace("\r\n ", "");
    for line in [
        "DTSTART:20270201T000000Z",
        "DTEND:20270201T093000Z",
        "SUMMARY:Bohol\\, by boat\\; and more\\, Red Carabao",
        "LOCATION:Tagbilaran Pier",
    ] {
        assert!(text.contains(line), "{line} isn't in {text}");
    }
    assert!(calendar.text().split("\r\n").all(|line| line.len() <= 75));

    // Nobody opens the ticket of another booking by changing the number...
    let other = create!(Booking::factory() { departure: &trip.departure }).await?;
    app.get(link.replace(
        &format!("/my-ticket/{}", trip.booking.id),
        &format!("/my-ticket/{}", other.id),
    ))
    .await
    .assert_forbidden();

    // A cancelled guest's link says so, and names nobody...
    let mut lead = trip.lead.clone();
    update!(lead {
        cancelled_at: laravel::now(),
        cancellation_fee_centavos: 0,
        cancellation_reason: "Ill"
    })
    .await?;
    let page = app.get(&link).await;
    page.assert_inertia()
        .equals("is_valid", false)
        .equals("code", Value::Null)
        .has_count("guests", 0);

    Ok(())
}

fn page_prop(page: &TestResponse, name: &str) -> String {
    let mut found = String::new();
    page.assert_inertia().satisfies(name, |value: String| {
        found = value;
        true
    });

    found
}
