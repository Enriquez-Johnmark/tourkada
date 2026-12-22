use app::models::{Booking, Company, Departure, DepartureStatus, FeeStep, Guest, TourPackage, User, cancellation_fee};
use app::testing::red_carabao;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

const PRICE: i64 = 250_000;

struct Office {
    company: Company,
    admin: User,
    package: TourPackage,
    trip: Departure,
}

impl Office {
    /// A trip on 1 February 2027. It is 1 January, at 9 in the morning in the Philippines.
    async fn open(app: &Application) -> laravel::Result<Self> {
        let company = red_carabao().await?;
        app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
        let package = create!(TourPackage::factory().published() { base_price_centavos: PRICE }).await?;

        Ok(Self {
            company,
            admin: User::factory().admin().create().await?,
            trip: create!(Departure::factory().status(DepartureStatus::Scheduled) {
                tour_package: &package,
                departs_on: date(2027, 2, 1),
                capacity: 12,
            })
            .await?,
            package,
        })
    }

    async fn book(&self, app: &Application, status: &str, guests: u32) -> laravel::Result<Booking> {
        app.post(format!("/departures/{}/bookings", self.trip.id))
            .json(json!({
                "source": "phone",
                "seats": [{ "rate_name": null, "count": guests }],
                "last_name": "Reyes",
                "contact_number": "+63 917 555 0101",
                "status": status,
            }))
            .acting_as(&self.admin)
            .await
            .assert_redirect_contains("/bookings/");

        Booking::query().order_by(Booking::id.desc()).first_or_fail().await
    }

    async fn cancel(&self, app: &Application, booking: &Booking, asked_on: &str) -> TestResponse {
        app.post(format!("/bookings/{}/cancellation", booking.id))
            .json(json!({ "asked_on": asked_on, "reason": "Sick" }))
            .acting_as(&self.admin)
            .await
    }

    /// What the page says a booking of one guest would pay for cancelling now.
    async fn fee_shown(&self, app: &Application, booking: &Booking, query: &str) -> laravel::Result<i64> {
        let guest = lead(booking).await?;
        let page = app
            .get(format!("/bookings/{}{query}", booking.id))
            .acting_as(&self.admin)
            .await;
        let mut fee = 0;

        page.assert_inertia().satisfies("fees", |fees: Value| {
            fee = fees[guest.id.to_string()].as_i64().unwrap();
            true
        });

        Ok(fee)
    }
}

async fn lead(booking: &Booking) -> laravel::Result<Guest> {
    Guest::query()
        .filter(Guest::booking_id.eq(booking.id) & Guest::is_lead.eq(true))
        .first_or_fail()
        .await
}

fn steps(rows: &[(i32, i32)]) -> Vec<FeeStep> {
    rows.iter()
        .map(|&(days_before, percent)| FeeStep { days_before, percent })
        .collect()
}

#[laravel::test]
async fn each_row_ends_at_midnight_in_the_philippines(app: Application) -> laravel::Result<()> {
    let office = Office::open(&app).await?;
    let booking = office.book(&app, "confirmed", 1).await?;

    // Midnight there is 4 in the afternoon in UTC...
    for (moment, fee) in [
        ("2027-01-18T15:59:59Z", 0),
        ("2027-01-18T16:00:00Z", PRICE / 2),
        ("2027-01-25T15:59:59Z", PRICE / 2),
        ("2027-01-25T16:00:00Z", PRICE * 3 / 4),
        ("2027-01-29T15:59:59Z", PRICE * 3 / 4),
        ("2027-01-29T16:00:00Z", PRICE),
        ("2027-02-01T01:00:00Z", PRICE),
        ("2027-02-02T01:00:00Z", PRICE),
    ] {
        app.travel_to(moment.parse::<Timestamp>()?);
        assert_eq!(office.fee_shown(&app, &booking, "").await?, fee, "{moment}");
    }

    Ok(())
}

#[laravel::test]
fn a_fee_is_at_least_the_minimum_and_never_more_than_the_price(_app: Application) {
    let table = steps(&[(14, 0), (7, 50), (0, 100)]);

    assert_eq!(cancellation_fee(&table, 0, PRICE, 20), 0);
    assert_eq!(cancellation_fee(&table, 50_000, PRICE, 20), 50_000);
    assert_eq!(cancellation_fee(&table, 50_000, PRICE, 7), 125_000);
    // A child's price can be lower than the package's minimum...
    assert_eq!(cancellation_fee(&table, 50_000, 30_000, 20), 30_000);
    assert_eq!(cancellation_fee(&table, 0, 33_333, 7), 16_666);
    assert_eq!(cancellation_fee(&table, 0, PRICE, -1), PRICE);
}

#[laravel::test]
async fn the_fee_counts_from_the_day_the_guest_asked(app: Application) -> laravel::Result<()> {
    let office = Office::open(&app).await?;
    let booking = office.book(&app, "confirmed", 2).await?;
    app.travel_to("2027-01-30T01:00:00Z".parse::<Timestamp>()?);

    assert_eq!(office.fee_shown(&app, &booking, "").await?, PRICE);
    assert_eq!(
        office.fee_shown(&app, &booking, "?asked_on=2027-01-20").await?,
        PRICE / 2
    );

    for day in ["2026-12-31", "2027-01-31", "soon", ""] {
        office.cancel(&app, &booking, day).await.assert_invalid(&["asked_on"]);
    }

    office.cancel(&app, &booking, "2027-01-20").await.assert_redirect();
    let guest = lead(&booking).await?;
    assert_eq!(guest.cancellation_asked_on, Some(date(2027, 1, 20)));
    assert_eq!(guest.cancellation_fee_centavos, Some(PRICE / 2));
    app.get(format!("/bookings/{}", booking.id))
        .acting_as(&office.admin)
        .await
        .assert_inertia()
        .equals("history.0.after.cancellation_fee_centavos", PRICE)
        .equals("history.0.after.asked_on", "2027-01-20");

    Ok(())
}

#[laravel::test]
async fn a_seat_that_was_never_confirmed_costs_nothing(app: Application) -> laravel::Result<()> {
    let office = Office::open(&app).await?;
    app.travel_to("2027-01-29T01:00:00Z".parse::<Timestamp>()?);
    let booking = office.book(&app, "held", 1).await?;

    office.cancel(&app, &booking, "2027-01-29").await.assert_redirect();
    assert_eq!(lead(&booking).await?.cancellation_fee_centavos, Some(0));

    Ok(())
}

#[laravel::test]
async fn a_no_show_pays_the_fee_of_the_day_unless_it_is_overridden(app: Application) -> laravel::Result<()> {
    let office = Office::open(&app).await?;
    let booking = office.book(&app, "confirmed", 1).await?;
    app.travel_to("2027-02-01T01:00:00Z".parse::<Timestamp>()?);
    let mut guest = lead(&booking).await?;
    update!(guest {
        no_show_at: laravel::now()
    })
    .await?;
    let page = async || {
        app.get(format!("/bookings/{}", booking.id))
            .acting_as(&office.admin)
            .await
    };

    page()
        .await
        .assert_inertia()
        .equals("guests.0.no_show_fee_centavos", PRICE);

    update!(guest {
        no_show_override_reason: "Hospital"
    })
    .await?;
    page().await.assert_inertia().missing("guests.0.no_show_fee_centavos");

    Ok(())
}

#[laravel::test]
async fn a_booking_keeps_the_fees_it_was_sold_with(app: Application) -> laravel::Result<()> {
    let mut office = Office::open(&app).await?;
    let first = office.book(&app, "confirmed", 1).await?;

    update!(office.company {
        cancellation_fees: steps(&[(0, 20)])
    })
    .await?;
    let second = office.book(&app, "confirmed", 1).await?;

    // A package's own fees win over the company's...
    update!(office.package {
        cancellation_fees: Some(Json(steps(&[(0, 10)]))),
        non_refundable_centavos: 40_000,
    })
    .await?;
    let third = office.book(&app, "confirmed", 1).await?;

    assert_eq!(office.fee_shown(&app, &first, "").await?, 0);
    assert_eq!(office.fee_shown(&app, &second, "").await?, PRICE / 5);
    assert_eq!(office.fee_shown(&app, &third, "").await?, 40_000);

    Ok(())
}

#[laravel::test]
async fn tables_with_gaps_or_falling_fees_are_refused(app: Application) -> laravel::Result<()> {
    let office = Office::open(&app).await?;
    let save = async |rows: Value| {
        app.put("/settings")
            .json(json!({ "name": "Red Carabao", "cancellation_fees": rows }))
            .acting_as(&office.admin)
            .await
    };
    let row = |days: i32, percent: i32| json!({ "days_before": days, "percent": percent });

    for (rows, field) in [
        (json!([]), "cancellation_fees"),
        (json!([row(7, 50)]), "cancellation_fees"),
        (json!([row(7, 50), row(7, 60), row(0, 100)]), "cancellation_fees"),
        (json!([row(3, 50), row(7, 60), row(0, 100)]), "cancellation_fees"),
        (json!([row(7, 60), row(0, 50)]), "cancellation_fees"),
        (
            json!([{ "days_before": "7", "percent": "60" }, row(0, 50)]),
            "cancellation_fees",
        ),
        (json!([row(7, 50), row(0, 101)]), "cancellation_fees.1.percent"),
    ] {
        save(rows).await.assert_invalid(&[field]);
    }

    save(json!([row(10, 25), row(0, 80)])).await.assert_redirect();
    let company = Company::find_or_fail(office.company.id).await?;
    assert_eq!(*company.cancellation_fees, steps(&[(10, 25), (0, 80)]));

    Ok(())
}
