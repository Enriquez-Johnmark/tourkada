use app::models::{
    AuditAction, AuditLog, Booking, CancellationRequest, CancellationRequestStatus, Departure, DepartureStatus,
    FeeStep, Guest, SeatState, User,
};
use app::testing::red_carabao;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

/// Every test starts on 20 January 2027, 12 days before the trip. Pilar has a confirmed booking for two guests, who
/// each paid ₱2,500. Cancelling costs half from 7 days before, and everything after that.
struct Sale {
    marco: User,
    pilar: User,
    booking: Booking,
    lead: Guest,
    other: Guest,
}

async fn sale(app: &Application) -> laravel::Result<Sale> {
    red_carabao().await?;
    app.travel_to("2027-01-20T01:00:00Z".parse::<Timestamp>()?);
    let pilar = User::factory().agent().create().await?;
    let departure = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        departs_on: date(2027, 2, 1),
        decision_on: date(2027, 1, 25),
    })
    .await?;
    let step = |days_before, percent| FeeStep { days_before, percent };
    let booking = create!(Booking::factory() {
        departure: &departure,
        agent: &pilar,
        cancellation_fees: vec![step(7, 50), step(0, 100)],
    })
    .await?;

    Ok(Sale {
        marco: User::factory().create().await?,
        lead: create!(Guest::factory().lead().confirmed() { booking: &booking }).await?,
        other: create!(Guest::factory().confirmed() { booking: &booking }).await?,
        pilar,
        booking,
    })
}

impl Sale {
    fn path(&self) -> String {
        format!("/agent/bookings/{}/cancellation-request", self.booking.id)
    }

    async fn ask(&self, app: &Application, guests: &[&Guest]) -> TestResponse {
        let ids: Vec<u64> = guests.iter().map(|guest| guest.id).collect();

        self.send(
            app,
            &self.pilar,
            &self.path(),
            json!({ "guest_ids": ids, "reason": "Ill" }),
        )
        .await
    }

    async fn send(&self, app: &Application, by: &User, path: &str, form: Value) -> TestResponse {
        app.post(path).json(form).acting_as(by).await
    }

    async fn answer(&self, app: &Application, answer: &str) -> laravel::Result<TestResponse> {
        let path = format!("/cancellation-requests/{}/{answer}", latest().await?.id);

        Ok(self
            .send(app, &self.marco, &path, json!({ "reason": "Asked twice" }))
            .await)
    }

    async fn states(&self) -> laravel::Result<[SeatState; 2]> {
        let now = laravel::now().timestamp();

        Ok([
            Guest::find_or_fail(self.lead.id).await?.state_at(now),
            Guest::find_or_fail(self.other.id).await?.state_at(now),
        ])
    }
}

async fn latest() -> laravel::Result<CancellationRequest> {
    CancellationRequest::query()
        .order_by(CancellationRequest::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn seats_are_released_when_a_manager_accepts(app: Application) -> laravel::Result<()> {
    let sale = sale(&app).await?;
    sale.ask(&app, &[&sale.other]).await.assert_redirect();
    assert_eq!(sale.states().await?, [SeatState::Confirmed, SeatState::Confirmed]);
    app.get("/bookings?show=requests")
        .acting_as(&sale.marco)
        .await
        .assert_inertia()
        .has_count("bookings.data", 1)
        .equals("waiting", 1);

    // Ten days later the fee would be the full price, but the day of the request counts...
    app.travel_to("2027-01-30T01:00:00Z".parse::<Timestamp>()?);
    app.get(format!("/bookings/{}", sale.booking.id))
        .acting_as(&sale.marco)
        .await
        .assert_inertia()
        .equals("cancellation_requests.0.fee_centavos", 125_000)
        .equals("cancellation_requests.0.is_everyone", false);
    sale.answer(&app, "acceptance").await?.assert_redirect();

    assert_eq!(sale.states().await?, [SeatState::Confirmed, SeatState::Cancelled]);
    let gone = Guest::find_or_fail(sale.other.id).await?;
    assert_eq!(gone.cancellation_fee_centavos, Some(125_000));
    assert_eq!(gone.cancellation_asked_on, Some(date(2027, 1, 20)));
    let request = latest().await?;
    assert_eq!(request.status, CancellationRequestStatus::Accepted);
    assert_eq!(request.decided_by, Some(sale.marco.id));

    sale.answer(&app, "acceptance").await?.assert_invalid(&["status"]);
    sale.answer(&app, "dismissal").await?.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_request_for_everyone_covers_guests_added_later(app: Application) -> laravel::Result<()> {
    let sale = sale(&app).await?;
    sale.ask(&app, &[&sale.lead, &sale.other]).await.assert_redirect();
    let added = create!(Guest::factory().confirmed() { booking: &sale.booking }).await?;

    sale.answer(&app, "acceptance").await?.assert_redirect();
    assert_eq!(sale.states().await?, [SeatState::Cancelled, SeatState::Cancelled]);
    assert!(Guest::find_or_fail(added.id).await?.cancelled_at.is_some());

    Ok(())
}

#[laravel::test]
async fn dismissing_needs_a_reason_and_keeps_the_booking(app: Application) -> laravel::Result<()> {
    let sale = sale(&app).await?;
    sale.ask(&app, &[&sale.other]).await.assert_redirect();
    let path = format!("/cancellation-requests/{}/dismissal", latest().await?.id);
    sale.send(&app, &sale.marco, &path, json!({}))
        .await
        .assert_invalid(&["reason"]);
    sale.answer(&app, "dismissal").await?.assert_redirect();

    assert_eq!(sale.states().await?, [SeatState::Confirmed, SeatState::Confirmed]);
    app.get(format!("/agent/bookings/{}", sale.booking.id))
        .acting_as(&sale.pilar)
        .await
        .assert_inertia()
        .equals("cancellation_requests.0.dismissal_reason", "Asked twice");

    // Dismissing never blocks a new request...
    sale.ask(&app, &[&sale.other]).await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_request_can_be_withdrawn_until_it_is_answered(app: Application) -> laravel::Result<()> {
    let sale = sale(&app).await?;
    let withdraw = async || app.delete(sale.path()).acting_as(&sale.pilar).await;
    sale.ask(&app, &[&sale.other]).await.assert_redirect();
    sale.ask(&app, &[&sale.lead]).await.assert_invalid(&["status"]);

    withdraw().await.assert_redirect();
    assert_eq!(latest().await?.status, CancellationRequestStatus::Withdrawn);
    sale.answer(&app, "acceptance").await?.assert_invalid(&["status"]);
    withdraw().await.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn cancelling_by_hand_also_answers_the_request(app: Application) -> laravel::Result<()> {
    let sale = sale(&app).await?;
    sale.ask(&app, &[&sale.other]).await.assert_redirect();
    let path = format!("/bookings/{}/guests/{}/cancellation", sale.booking.id, sale.other.id);
    let form = json!({ "asked_on": "2027-01-20", "reason": "They called" });
    sale.send(&app, &sale.marco, &path, form).await.assert_redirect();

    assert_eq!(latest().await?.status, CancellationRequestStatus::Accepted);

    Ok(())
}

#[laravel::test]
async fn a_request_names_guests_who_are_still_coming(app: Application) -> laravel::Result<()> {
    let sale = sale(&app).await?;
    let stranger = create!(Guest::factory().confirmed() { booking: Booking::factory() }).await?;
    let gone = create!(Guest::factory().cancelled() { booking: &sale.booking }).await?;

    sale.ask(&app, &[]).await.assert_invalid(&["guest_ids"]);
    for wrong in [&stranger, &gone] {
        sale.ask(&app, &[&sale.other, wrong])
            .await
            .assert_invalid(&["guest_ids"]);
    }

    app.travel_to("2027-02-02T01:00:00Z".parse::<Timestamp>()?);
    sale.ask(&app, &[&sale.other]).await.assert_invalid(&["status"]);
    let asked = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::CancellationRequested))
        .count()
        .await?;
    assert_eq!(asked, 0);

    Ok(())
}
