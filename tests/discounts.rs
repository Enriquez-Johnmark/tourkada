use app::models::{
    AffiliateCode, AuditAction, AuditLog, Booking, Departure, DepartureStatus, Discount, DiscountKind, DiscountRequest,
    DiscountRequestStatus, ExtraRate, Guest, Role, TourPackage, User,
};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines, a month before a trip that costs
/// ₱2,500 and ₱1,500 for a child.
struct Office {
    ana: User,
    marco: User,
    pilar: User,
    trip: Departure,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
        base_price_centavos: 250_000,
        extra_rates: vec![ExtraRate { name: "Child".to_owned(), price_centavos: 150_000 }],
    })
    .await?;

    Ok(Office {
        ana: User::factory().admin().create().await?,
        marco: User::factory().create().await?,
        pilar: User::factory().agent().create().await?,
        trip: create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &package,
            departs_on: date(2027, 2, 1),
            decision_on: date(2027, 1, 25),
            capacity: 20,
        })
        .await?,
    })
}

impl Office {
    /// Book one adult and one child, with a code if there is one.
    async fn book(&self, app: &Application, by: &User, code: &str) -> TestResponse {
        let start = if by.role == Role::Agent { "/agent" } else { "" };

        app.post(format!("{start}/departures/{}/bookings", self.trip.id))
            .json(json!({
                "source": "phone",
                "seats": [{ "rate_name": null, "count": 1 }, { "rate_name": "Child", "count": 1 }],
                "last_name": "Reyes",
                "contact_number": "+63 917 555 0101",
                "status": "held",
                "affiliate_code": code,
            }))
            .acting_as(by)
            .await
    }

    async fn ask(&self, app: &Application, booking: &Booking, kind: &str, amount: i64) -> TestResponse {
        let field = if kind == "percent" {
            "discount_percent"
        } else {
            "discount_centavos"
        };
        post(
            app,
            &self.pilar,
            &format!("/agent/bookings/{}/discount-requests", booking.id),
            json!({ "discount_kind": kind, field: amount, "reason": "They come every year" }),
        )
        .await
    }
}

async fn post(app: &Application, by: &User, path: &str, form: Value) -> TestResponse {
    app.post(path).json(form).acting_as(by).await
}

async fn latest_booking() -> laravel::Result<Booking> {
    Booking::query()
        .with(Booking::guests)
        .order_by(Booking::id.desc())
        .first_or_fail()
        .await
}

async fn latest_request() -> laravel::Result<DiscountRequest> {
    DiscountRequest::query()
        .order_by(DiscountRequest::id.desc())
        .first_or_fail()
        .await
}

async fn code(agent: &User, code: &str, discount: Option<Discount>) -> laravel::Result<AffiliateCode> {
    create!(AffiliateCode::factory() { agent: agent, code: code, discount: discount }).await
}

fn percent(amount: i64) -> Discount {
    Discount {
        kind: DiscountKind::Percent,
        amount,
    }
}

fn pesos_off(pesos: i64) -> Discount {
    Discount {
        kind: DiscountKind::Fixed,
        amount: pesos * 100,
    }
}

#[laravel::test]
async fn a_manager_creates_a_code_and_sets_its_discount(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let new = |agent: &User, code: &str| json!({ "agent_id": agent.id, "code": code });
    let create = async |form: Value| post(&app, &office.marco, "/affiliate-codes", form).await;

    create(new(&office.pilar, "no spaces")).await.assert_invalid(&["code"]);
    create(new(&office.marco, "MARCO10"))
        .await
        .assert_invalid(&["agent_id"]);
    let suspended = User::factory().agent().suspended().create().await?;
    create(new(&suspended, "GONE10")).await.assert_invalid(&["agent_id"]);
    create(new(&office.pilar, "pilar10")).await.assert_redirect();
    create(new(&office.pilar, "PILAR10")).await.assert_invalid(&["code"]);

    let code = AffiliateCode::query().first_or_fail().await?;
    assert_eq!((code.code.as_str(), code.discount), ("PILAR10", None));

    let path = format!("/affiliate-codes/{}", code.id);
    let save = async |form: Value| app.put(&path).json(form).acting_as(&office.marco).await;
    save(json!({ "discount_kind": "percent", "is_active": true }))
        .await
        .assert_invalid(&["discount_percent"]);
    save(json!({ "discount_kind": "percent", "discount_percent": 101, "is_active": true }))
        .await
        .assert_invalid(&["discount_percent"]);
    let backwards = json!({
        "discount_kind": "percent", "discount_percent": 10, "is_active": true,
        "starts_on": "2027-02-02", "ends_on": "2027-02-01",
    });
    save(backwards).await.assert_invalid(&["ends_on"]);
    save(json!({ "discount_kind": "percent", "discount_percent": 10, "is_active": true }))
        .await
        .assert_redirect_to("/affiliate-codes");
    let code = AffiliateCode::query().first_or_fail().await?;
    assert_eq!(code.discount.as_deref(), Some(&percent(10)));

    // A used code stays, so nobody loses track of who sent the customer...
    office.book(&app, &office.marco, "PILAR10").await.assert_redirect();
    app.delete(&path)
        .acting_as(&office.marco)
        .await
        .assert_invalid(&["status"]);
    app.delete(format!("/staff/{}", office.pilar.id))
        .acting_as(&office.ana)
        .await
        .assert_invalid(&["staff"]);

    Ok(())
}

#[laravel::test]
async fn a_code_takes_its_discount_off_each_price_and_keeps_it(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut code = code(&office.pilar, "PILAR10", Some(percent(10))).await?;

    office.book(&app, &office.marco, " pilar10 ").await.assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(booking.affiliate_code_id, Some(code.id));
    assert_eq!(booking.agent_id, None);
    assert_eq!(booking.total(), 225_000 + 135_000);
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::BookingCreated))
        .first_or_fail()
        .await?;
    let kept = entry.after.unwrap();
    assert_eq!(
        (&kept["affiliate_code"], &kept["total_centavos"]),
        (&json!("PILAR10"), &json!(360_000))
    );

    // The cancellation fee is a share of what the guest pays, not of the list price...
    let mut guest = booking.guests.iter().find(|guest| guest.is_lead).unwrap().clone();
    update!(guest {
        confirmed_at: laravel::now()
    })
    .await?;
    assert_eq!(
        booking.fee_for(&guest, date(2027, 2, 1), date(2027, 2, 1))?,
        guest.price_centavos * 90 / 100
    );

    update!(code { discount: percent(50) }).await?;
    assert_eq!(latest_booking().await?.total(), 360_000);
    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals("guests.0.discount_centavos", 25_000)
        .equals("code.code", "PILAR10");

    Ok(())
}

#[laravel::test]
async fn a_fixed_discount_never_makes_a_price_negative(_app: Application) {
    assert_eq!(pesos_off(200).off(150_000), 20_000);
    assert_eq!(pesos_off(2_000).off(150_000), 150_000);
    assert_eq!(percent(15).off(33), 4);
}

#[laravel::test]
async fn a_code_records_the_referral_even_without_a_discount(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let plain = code(&office.pilar, "PLAIN", None).await?;
    let mut summer = code(&office.pilar, "SUMMER", Some(percent(10))).await?;

    // Without a discount, before its first day, on its last day and after it...
    for (used, first, last, total) in [
        (&plain, None, None, 400_000),
        (&summer, Some(date(2027, 1, 2)), None, 400_000),
        (&summer, Some(date(2026, 12, 1)), Some(date(2027, 1, 1)), 360_000),
        (&summer, None, Some(date(2026, 12, 31)), 400_000),
    ] {
        let mut code = AffiliateCode::find_or_fail(used.id).await?;
        update!(code {
            starts_on: first,
            ends_on: last
        })
        .await?;
        office.book(&app, &office.marco, &used.code).await.assert_redirect();
        let booking = latest_booking().await?;
        assert_eq!((booking.affiliate_code_id, booking.total()), (Some(used.id), total));
    }

    summer.refresh().await?;
    update!(summer { is_active: false }).await?;
    for wrong in ["SUMMER", "NOBODY"] {
        office
            .book(&app, &office.marco, wrong)
            .await
            .assert_invalid(&["affiliate_code"]);
    }

    let mut pilar = office.pilar.clone();
    update!(pilar {
        suspended_at: laravel::now()
    })
    .await?;
    office
        .book(&app, &office.marco, "PLAIN")
        .await
        .assert_invalid(&["affiliate_code"]);

    Ok(())
}

#[laravel::test]
async fn an_agent_uses_only_their_own_codes(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let ramon = User::factory().agent().create().await?;
    code(&office.pilar, "PILAR10", Some(percent(10))).await?;

    office
        .book(&app, &ramon, "PILAR10")
        .await
        .assert_invalid(&["affiliate_code"]);
    office.book(&app, &office.pilar, "PILAR10").await.assert_redirect();
    assert_eq!(latest_booking().await?.total(), 360_000);

    app.get(format!("/agent/departures/{}/bookings/create", office.trip.id))
        .acting_as(&ramon)
        .await
        .assert_dont_see("PILAR10");

    Ok(())
}

#[laravel::test]
async fn a_requested_discount_changes_nothing_until_a_manager_approves_it(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    office.book(&app, &office.pilar, "").await.assert_redirect();
    let booking = latest_booking().await?;

    office
        .ask(&app, &booking, "percent", 0)
        .await
        .assert_invalid(&["discount_percent"]);
    office.ask(&app, &booking, "percent", 10).await.assert_redirect();
    office
        .ask(&app, &booking, "percent", 5)
        .await
        .assert_invalid(&["status"]);
    assert_eq!(latest_booking().await?.total(), 400_000);
    app.get("/bookings?show=requests")
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .has_count("bookings.data", 1);

    let path = format!("/discount-requests/{}", latest_request().await?.id);
    post(&app, &office.pilar, &format!("{path}/approval"), json!({}))
        .await
        .assert_forbidden();
    post(&app, &office.marco, &format!("{path}/refusal"), json!({}))
        .await
        .assert_invalid(&["reason"]);
    post(&app, &office.marco, &format!("{path}/approval"), json!({}))
        .await
        .assert_redirect();
    assert_eq!(latest_booking().await?.total(), 360_000);
    app.get("/bookings?show=requests")
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .has_count("bookings.data", 0);

    // Nobody answers twice...
    post(
        &app,
        &office.marco,
        &format!("{path}/refusal"),
        json!({ "reason": "Oops" }),
    )
    .await
    .assert_invalid(&["status"]);

    // Refusing a later request leaves the approved one alone...
    office.ask(&app, &booking, "percent", 10).await.assert_redirect();
    let request = latest_request().await?;
    post(
        &app,
        &office.marco,
        &format!("/discount-requests/{}/refusal", request.id),
        json!({ "reason": "Once is enough" }),
    )
    .await
    .assert_redirect();
    assert_eq!(latest_request().await?.status, DiscountRequestStatus::Refused);
    assert_eq!(latest_booking().await?.total(), 360_000);
    app.get(format!("/agent/bookings/{}", booking.id))
        .acting_as(&office.pilar)
        .await
        .assert_see("Once is enough");

    Ok(())
}

#[laravel::test]
async fn a_discount_over_ten_percent_needs_an_admin(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;

    // ₱200 is less than 10% for the adult, but more for the child...
    for (kind, amount, total) in [("percent", 11, 356_000), ("fixed", 20_000, 360_000)] {
        office.book(&app, &office.pilar, "").await.assert_redirect();
        let booking = latest_booking().await?;
        office.ask(&app, &booking, kind, amount).await.assert_redirect();
        let path = format!("/discount-requests/{}/approval", latest_request().await?.id);

        post(&app, &office.marco, &path, json!({}))
            .await
            .assert_invalid(&["status"]);
        assert_eq!(latest_booking().await?.total(), 400_000);
        post(&app, &office.ana, &path, json!({})).await.assert_redirect();
        assert_eq!(latest_booking().await?.total(), total);
    }

    Ok(())
}

#[laravel::test]
async fn nobody_approves_their_own_request(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    office.book(&app, &office.pilar, "").await.assert_redirect();
    let booking = latest_booking().await?;
    office.ask(&app, &booking, "percent", 5).await.assert_redirect();
    let path = format!("/discount-requests/{}", latest_request().await?.id);

    // The agent joins the company before anyone answers...
    let mut pilar = office.pilar.clone();
    update!(pilar { role: Role::Manager }).await?;
    post(&app, &pilar, &format!("{path}/approval"), json!({}))
        .await
        .assert_invalid(&["status"]);
    assert_eq!(latest_request().await?.status, DiscountRequestStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn only_the_larger_of_two_discounts_applies(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    code(&office.pilar, "PILAR200", Some(pesos_off(200))).await?;
    office.book(&app, &office.pilar, "PILAR200").await.assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(booking.total(), 400_000 - 2 * 20_000);

    office.ask(&app, &booking, "percent", 10).await.assert_redirect();
    let path = format!("/discount-requests/{}/approval", latest_request().await?.id);
    post(&app, &office.marco, &path, json!({})).await.assert_redirect();

    // 10% is ₱250 for the adult, and ₱200 is more than 10% of the child's price...
    assert_eq!(latest_booking().await?.total(), 400_000 - 25_000 - 20_000);

    Ok(())
}

#[laravel::test]
async fn a_cancelled_booking_or_a_trip_that_left_gets_no_discount(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    office.book(&app, &office.pilar, "").await.assert_redirect();
    let booking = latest_booking().await?;
    office.ask(&app, &booking, "percent", 5).await.assert_redirect();
    let path = format!("/discount-requests/{}/approval", latest_request().await?.id);

    for mut guest in Guest::query().get().await? {
        update!(guest {
            cancelled_at: laravel::now(),
            cancellation_reason: "Ill"
        })
        .await?;
    }
    post(&app, &office.marco, &path, json!({}))
        .await
        .assert_invalid(&["status"]);
    app.get("/bookings?show=requests")
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .has_count("bookings.data", 0);

    office.book(&app, &office.pilar, "").await.assert_redirect();
    let booking = latest_booking().await?;
    app.travel_to("2027-02-02T01:00:00Z".parse::<Timestamp>()?);
    office
        .ask(&app, &booking, "percent", 5)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_promo_code_belongs_to_the_company_and_always_has_a_discount(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    post(&app, &office.marco, "/affiliate-codes", json!({ "code": "summer10" }))
        .await
        .assert_redirect();
    let promo = AffiliateCode::query().first_or_fail().await?;
    assert_eq!((promo.code.as_str(), promo.agent_id), ("SUMMER10", None));
    // Nothing yet, so nobody can use it...
    office
        .book(&app, &office.marco, "SUMMER10")
        .await
        .assert_invalid(&["affiliate_code"]);

    let address = format!("/affiliate-codes/{}", promo.id);
    let set = async |form: Value| app.put(&address).json(form).acting_as(&office.marco).await;
    set(json!({ "is_active": true }))
        .await
        .assert_invalid(&["discount_kind"]);
    set(json!({ "discount_kind": "percent", "discount_percent": 10, "ends_on": "2027-01-05", "is_active": true }))
        .await
        .assert_redirect();
    office
        .book(&app, &office.pilar, "SUMMER10")
        .await
        .assert_invalid(&["affiliate_code"]);
    office.book(&app, &office.marco, "summer10").await.assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(booking.total(), 225_000 + 135_000);

    // It sends nobody to the company, so nobody gets points for it...
    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals("code.agent", Value::Null);
    let mut guests = Guest::query().filter(Guest::booking_id.eq(booking.id)).get().await?;
    for guest in &mut guests {
        update!(guest {
            confirmed_at: laravel::now(),
            held_until: None::<Timestamp>
        })
        .await?;
    }
    app::actions::points::give(&office.marco, &office.trip).await?;
    assert_eq!(latest_booking().await?.agent_points, None);

    app.travel_to("2027-01-06T01:00:00Z".parse::<Timestamp>()?);
    office
        .book(&app, &office.marco, "SUMMER10")
        .await
        .assert_invalid(&["affiliate_code"]);

    Ok(())
}

#[laravel::test]
async fn a_code_stops_at_its_limit_and_starts_again_when_a_booking_ends(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mut pilars = code(&office.pilar, "PILAR", Some(percent(10))).await?;
    update!(pilars { max_bookings: 1 }).await?;
    let mut promo = create!(AffiliateCode {
        code: "PROMO",
        discount: percent(10),
        max_bookings: 1
    })
    .await?;

    for text in ["PILAR", "PROMO"] {
        office.book(&app, &office.marco, text).await.assert_redirect();
        assert!(latest_booking().await?.code_discount.is_some());
    }

    // The agent sent this one too, but it costs the full price...
    office.book(&app, &office.marco, "PILAR").await.assert_redirect();
    let booking = latest_booking().await?;
    assert_eq!(booking.affiliate_code_id, Some(pilars.id));
    assert_eq!(booking.code_discount, None);
    office
        .book(&app, &office.marco, "PROMO")
        .await
        .assert_invalid(&["affiliate_code"]);

    // Two days later nobody holds a seat any more, so the discounts are free again...
    app.travel_to("2027-01-04T01:00:00Z".parse::<Timestamp>()?);
    for text in ["PILAR", "PROMO"] {
        office.book(&app, &office.marco, text).await.assert_redirect();
        assert!(latest_booking().await?.code_discount.is_some());
    }

    update!(promo { max_bookings: 2 }).await?;
    office.book(&app, &office.marco, "PROMO").await.assert_redirect();
    app.get("/affiliate-codes")
        .acting_as(&office.marco)
        .await
        .assert_inertia()
        .equals(format!("discounted.{}", promo.id).as_str(), 2);

    Ok(())
}
