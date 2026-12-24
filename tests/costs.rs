use app::actions::costs;
use app::models::{AuditAction, AuditLog, Booking, Departure, DepartureStatus, Guest, TourPackage, User};
use app::testing::red_carabao;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::Value;

struct Office {
    manager: User,
    package: TourPackage,
    trip: Departure,
}

async fn trip(package: &TourPackage, day: i8) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Completed) {
        tour_package: package,
        departs_on: date(2027, 2, day),
        decision_on: date(2027, 1, 25),
    })
    .await
}

async fn office() -> laravel::Result<Office> {
    red_carabao().await?;
    let package = TourPackage::factory().published().create().await?;

    Ok(Office {
        manager: User::factory().create().await?,
        trip: trip(&package, 10).await?,
        package,
    })
}

async fn save(app: &Application, user: &User, trip: &Departure, costs: Value) -> TestResponse {
    app.put(format!("/departures/{}/costs", trip.id))
        .json(json!({ "costs": costs }))
        .acting_as(user)
        .await
}

fn list() -> Value {
    json!([
        { "name": "Boat", "centavos": 350_000, "per": "trip" },
        { "name": "Lunch", "centavos": 25_050, "per": "guest" },
    ])
}

#[laravel::test]
async fn the_profit_matches_the_bookings_and_the_list_of_costs(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    // Half of the price is the fee for cancelling on the day...
    let booking = create!(Booking::factory() {
        departure: &office.trip,
        cancellation_fees: vec![app::models::FeeStep { days_before: 0, percent: 50 }],
    })
    .await?;
    let guest = || Guest::factory().confirmed().for_(Guest::booking, &booking);
    create!(guest() { price_centavos: 250_000 }).await?;
    // Nobody was sure about this one, so they owe nothing...
    create!(Guest::factory() { booking: &booking, price_centavos: 250_000 }).await?;
    create!(guest() { price_centavos: 200_000, no_show_at: laravel::now() }).await?;
    create!(guest() {
        price_centavos: 200_000,
        no_show_at: laravel::now(),
        no_show_override_reason: "Her flight was cancelled",
    })
    .await?;
    create!(guest().cancelled() { price_centavos: 250_000, cancellation_fee_centavos: 60_000 }).await?;

    save(&app, &office.manager, &office.trip, list())
        .await
        .assert_redirect();

    let guests = 3;
    let owed = 250_000 + 100_000 + 60_000;
    let costs = 350_000 + guests * 25_050;
    let money = json!({
        "guests": guests,
        "owed_centavos": owed,
        "fees_centavos": 0,
        "costs_centavos": costs,
        "profit_centavos": owed - costs,
    });

    app.get(format!("/departures/{}/costs", office.trip.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("money", money.clone())
        .equals("costs", list());
    app.get("/reports?from=2027-02-01&to=2027-02-28")
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("departures.0.money", money.clone())
        .equals("money", money);
    app.get("/reports/export?from=2027-02-01&to=2027-02-28")
        .acting_as(&office.manager)
        .await
        .assert_see_text("\"4100.00\",\"0.00\",\"4251.50\",\"-151.50\"");

    let entry = AuditLog::query().sole().await?;
    assert_eq!(entry.action, AuditAction::CostsChanged);

    Ok(())
}

#[laravel::test]
async fn the_reports_count_a_boat_paid_for_a_trip_that_never_left(app: Application) -> laravel::Result<()> {
    let mut office = office().await?;
    save(&app, &office.manager, &office.trip, list())
        .await
        .assert_redirect();
    update!(office.trip {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Storm",
    })
    .await?;

    app.get("/reports?from=2027-02-01&to=2027-02-28")
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("totals.departures", 0)
        .equals("money.profit_centavos", -350_000);

    Ok(())
}

#[laravel::test]
async fn a_new_trip_can_start_with_the_costs_of_the_last_one(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    save(&app, &office.manager, &office.trip, list())
        .await
        .assert_redirect();
    let next = trip(&office.package, 17).await?;
    trip(&office.package, 12).await?;

    app.get(format!("/departures/{}/costs", next.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("latest.departs_on", "2027-02-10")
        .equals("latest.costs", list());
    app.get(format!("/departures/{}/costs", office.trip.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("latest", Value::Null);

    Ok(())
}

#[laravel::test]
async fn costs_stay_with_the_office(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let guide = User::factory().field_staff().create().await?;
    office.trip.staff().attach(&guide).await?;

    save(&app, &guide, &office.trip, list()).await.assert_forbidden();
    save(
        &app,
        &office.manager,
        &office.trip,
        json!([{ "name": "", "centavos": -5, "per": "trip" }]),
    )
    .await
    .assert_invalid(&["costs.0.name", "costs.0.centavos"]);

    // Every page gets a departure in its own way, and none of them may bring the costs along...
    save(&app, &office.manager, &office.trip, list())
        .await
        .assert_redirect();
    let trip = Departure::find_or_fail(office.trip.id).await?;
    assert!(!trip.costs.is_empty() && !serde_json::to_string(&trip)?.contains("Lunch"));
    assert_eq!(costs::money(&[]).await?.len(), 0);

    Ok(())
}
