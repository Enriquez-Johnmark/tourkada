use app::models::{
    AffiliateCode, AuditAction, AuditLog, Booking, Departure, DepartureStatus, Discount, DiscountKind, DiscountRequest,
    Guest, TourPackage, User,
};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

/// Every test starts on 1 February 2027, at 9 in the morning in the Philippines, an hour after a trip left.
struct Trip {
    marco: User,
    pilar: User,
    code: AffiliateCode,
    departure: Departure,
}

async fn trip(app: &Application) -> laravel::Result<Trip> {
    red_carabao().await?;
    app.travel_to("2027-02-01T01:00:00Z".parse::<Timestamp>()?);
    let pilar = User::factory().agent().create().await?;
    let package = TourPackage::factory().published().create().await?;

    Ok(Trip {
        marco: User::factory().create().await?,
        code: create!(AffiliateCode::factory() { agent: &pilar, code: "PILAR10" }).await?,
        pilar,
        departure: create!(Departure::factory().status(DepartureStatus::Confirmed) {
            tour_package: &package,
            departs_on: date(2027, 2, 1),
            departure_time: "08:00",
            decision_on: date(2027, 1, 25),
        })
        .await?,
    })
}

impl Trip {
    /// A booking of the agent's own.
    async fn own(&self) -> laravel::Result<Booking> {
        create!(Booking::factory() { departure: &self.departure, agent: &self.pilar }).await
    }

    /// A booking that the office made, with the agent's code.
    async fn sent(&self) -> laravel::Result<Booking> {
        create!(Booking::factory() { departure: &self.departure, affiliate_code: &self.code }).await
    }

    async fn complete(&self, app: &Application) -> TestResponse {
        app.post(format!("/departures/{}/completion", self.departure.id))
            .acting_as(&self.marco)
            .await
    }
}

/// A guest who paid ₱2,550.
async fn guest(booking: &Booking) -> laravel::Result<Guest> {
    create!(Guest::factory().confirmed() { booking: booking, price_centavos: 255_000 }).await
}

async fn points(booking: &Booking) -> laravel::Result<Option<i64>> {
    Ok(Booking::find_or_fail(booking.id).await?.agent_points)
}

#[laravel::test]
async fn points_are_given_once_when_the_departure_is_completed(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let (mut own, sent) = (trip.own().await?, trip.sent().await?);
    let nobodys = create!(Booking::factory() { departure: &trip.departure }).await?;
    for booking in [&own, &own, &sent, &nobodys] {
        guest(booking).await?;
    }
    update!(own {
        approved_discount: Discount {
            kind: DiscountKind::Percent,
            amount: 10,
        },
    })
    .await?;
    assert_eq!(points(&own).await?, None);

    trip.complete(&app).await.assert_redirect();
    trip.complete(&app).await.assert_invalid(&["status"]);

    // Two guests at ₱2,295 after the discount, and one at ₱2,550 without...
    assert_eq!(points(&own).await?, Some(45));
    assert_eq!(points(&sent).await?, Some(25));
    assert_eq!(points(&nobodys).await?, None);
    let entries = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::PointsGiven))
        .order_by(AuditLog::id.asc())
        .get()
        .await?;
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[1].after.as_ref(),
        Some(&json!({ "agent": trip.pilar.name, "points": 25 }))
    );

    Ok(())
}

#[laravel::test]
async fn guests_who_did_not_travel_earn_nothing(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let (cancelled, waiting, mixed) = (trip.own().await?, trip.sent().await?, trip.own().await?);
    let mut left = guest(&cancelled).await?;
    update!(left {
        cancelled_at: laravel::now(),
        cancellation_reason: "Ill"
    })
    .await?;
    create!(Guest::factory() { booking: &waiting }).await?;
    guest(&mixed).await?;
    let mut absent = guest(&mixed).await?;
    update!(absent {
        no_show_at: laravel::now()
    })
    .await?;

    trip.complete(&app).await.assert_redirect();
    assert_eq!(points(&cancelled).await?, Some(0));
    assert_eq!(points(&waiting).await?, Some(0));
    assert_eq!(points(&mixed).await?, Some(25));

    Ok(())
}

#[laravel::test]
async fn a_discount_after_the_trip_cannot_change_the_total(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let own = trip.own().await?;
    guest(&own).await?;
    let request = create!(DiscountRequest::factory() { booking: &own, agent: &trip.pilar }).await?;
    trip.complete(&app).await.assert_redirect();

    let path = format!("/discount-requests/{}", request.id);
    app.post(format!("{path}/approval"))
        .acting_as(&trip.marco)
        .await
        .assert_invalid(&["status"]);
    app.post(format!("{path}/refusal"))
        .json(json!({ "reason": "The trip is over" }))
        .acting_as(&trip.marco)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn an_agent_sees_what_they_sent_without_the_guests_of_others(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let (own, sent) = (trip.own().await?, trip.sent().await?);
    guest(&own).await?;
    let name = guest(&sent).await?.last_name.unwrap();
    trip.complete(&app).await.assert_redirect();

    let page = app.get("/agent/referrals").acting_as(&trip.pilar).await;
    page.assert_dont_see(&sent.reference).assert_dont_see(&name);
    page.assert_inertia()
        .component("agent/Referrals")
        .equals("points", 50)
        .has_count("referrals.data", 2)
        .equals("referrals.data.0.own_reference", json!(null))
        .equals("referrals.data.0.code", "PILAR10")
        .equals("referrals.data.1.own_reference", own.reference.as_str())
        .equals("codes.0.code", "PILAR10");

    let ramon = User::factory().agent().create().await?;
    app.get("/agent/referrals")
        .acting_as(&ramon)
        .await
        .assert_inertia()
        .equals("points", 0)
        .has_count("referrals.data", 0)
        .has_count("codes", 0);

    Ok(())
}

#[laravel::test]
async fn the_report_shows_what_each_agent_brought(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let (own, sent) = (trip.own().await?, trip.sent().await?);
    for booking in [&own, &own, &sent] {
        guest(booking).await?;
    }
    trip.complete(&app).await.assert_redirect();

    app.get("/reports?from=2027-02-01&to=2027-02-28")
        .acting_as(&trip.marco)
        .await
        .assert_inertia()
        .equals(
            "agents",
            json!([{ "name": trip.pilar.name, "bookings": 2, "guests": 3, "points": 51 + 25 }]),
        );

    Ok(())
}
