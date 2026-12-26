//! W5.2, W13.2, W13.6, W13.9, W16.2 and W16.3: a seat, a boat or a van is never sold twice, and no payment or gift voucher
//! counts twice, checked with requests that really run at the same time. Every other test runs in one transaction, where
//! requests can only take turns, so these commit to a database of their own.

use app::actions::{boats, online_payments, payment_matching, rides, seats};
use app::models::{
    AffiliateCode, BoatTrip, Booking, Departure, DepartureStatus, Discount, DiscountKind, GiftVoucher, Guest,
    OnlinePayment, OnlinePaymentStatus, Payment, PaymentStatus, PaymentWay, Ride, User, Vehicle, VehicleKind,
};
use app::philippine_time;
use app::tenancy::{self, Tenant};
use app::testing::{configure_with_commits, red_carabao};
use laravel::http::client;
use laravel::model::create;
use laravel::stream::{self, StreamExt, TryStreamExt};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{db, task};

const PEOPLE: usize = 12;
const ROUNDS: usize = 5;

fn app_with_real_connections() -> Application {
    let url = std::env::var("DATABASE_URL").ok().unwrap_or_else(|| {
        let env = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).unwrap_or_default();

        env.lines()
            .find_map(|line| line.strip_prefix("DATABASE_URL="))
            .expect("DATABASE_URL is set in the shell or in .env")
            .to_owned()
    });

    configure_with_commits()
        .with_env("DATABASE_URL", format!("{url}_races"))
        .with_env("DB_MAX_CONNECTIONS", (PEOPLE * 2).to_string())
        .create()
}

#[laravel::test(app = app_with_real_connections)]
async fn many_people_taking_the_last_seat_never_sell_it_twice(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();

    let company = db::transaction(async |_| red_carabao().await).await?;
    let inside = Tenant::Company(company.id);
    let manager = tenancy::within(inside, async || User::factory().create().await).await?;

    for _ in 0..ROUNDS {
        // Everyone books the last seat at once...
        let trip = trip(inside).await?;
        let sold = book_at_once(&app, &trip, &manager, PEOPLE).await;
        assert_eq!(sold, 1);
        assert_eq!(taken(inside, &trip).await?, 1);

        // A hold runs out while its booking is being confirmed and others want the seat...
        let trip = self::trip(inside).await?;
        let booking = tenancy::within(inside, async || {
            let booking = create!(Booking::factory() { departure: &trip }).await?;
            Guest::factory()
                .lead()
                .expired()
                .for_(Guest::booking, &booking)
                .create()
                .await?;

            Ok(booking)
        })
        .await?;
        let confirm = async {
            app.post(format!("/bookings/{}/confirmation", booking.id))
                .json(json!({}))
                .acting_as(&manager)
                .await;

            tenancy::within(inside, async || {
                Guest::query()
                    .filter(Guest::booking_id.eq(booking.id) & Guest::confirmed_at.is_not_null())
                    .exists()
                    .await
            })
            .await
        };
        let (confirmed, sold) = task::join!(confirm, book_at_once(&app, &trip, &manager, PEOPLE - 1));
        assert_eq!(sold + usize::from(confirmed?), 1);
        assert_eq!(taken(inside, &trip).await?, 1);
    }

    // One receipt was sent for two bookings, and several people accept both at once. It counts once...
    for round in 0..ROUNDS {
        let payments = tenancy::within(inside, async || {
            let trip = create!(Departure::factory().status(DepartureStatus::Scheduled) { capacity: 9 }).await?;
            let mut payments = Vec::new();

            for _ in 0..2 {
                let booking = create!(Booking::factory() { departure: &trip }).await?;
                Guest::factory().lead().for_(Guest::booking, &booking).create().await?;
                payments.push(
                    create!(Payment::factory() {
                        booking: &booking,
                        amount_centavos: 250_000,
                        reference_key: format!("gcash:{round}"),
                    })
                    .await?,
                );
            }

            Ok(payments)
        })
        .await?;
        stream::iter((0..PEOPLE).map(|person| {
            app.post(format!("/payments/{}/acceptance", payments[person % 2].id))
                .json(json!({}))
                .acting_as(&manager)
                .into_future()
        }))
        .buffer_unordered(PEOPLE)
        .collect::<Vec<_>>()
        .await;
        let ids = payments.iter().map(|payment| payment.booking_id);
        let (accepted, confirmed) = tenancy::within(inside, async || {
            Ok((
                Payment::query()
                    .filter(Payment::booking_id.is_in(ids) & Payment::status.eq(PaymentStatus::Accepted))
                    .count()
                    .await?,
                Guest::query()
                    .filter(
                        Guest::booking_id.is_in(payments.iter().map(|payment| payment.booking_id))
                            & Guest::confirmed_at.is_not_null(),
                    )
                    .count()
                    .await?,
            ))
        })
        .await?;
        assert_eq!((accepted, confirmed), (1, 1));
    }

    // Cash is written down once, however often someone presses the button...
    let booking = tenancy::within(inside, async || {
        let trip = create!(Departure::factory().status(DepartureStatus::Scheduled) { capacity: 9 }).await?;
        let booking = create!(Booking::factory() { departure: &trip }).await?;
        Guest::factory().lead().for_(Guest::booking, &booking).create().await?;

        Ok(booking)
    })
    .await?;
    let today = philippine_time::today()?;
    stream::iter((0..PEOPLE).map(|_| {
        app.post(format!("/bookings/{}/payments", booking.id))
            .json(json!({ "way": "Cash", "amount_centavos": 50_000, "paid_on": today }))
            .acting_as(&manager)
            .into_future()
    }))
    .buffer_unordered(PEOPLE)
    .collect::<Vec<_>>()
    .await;
    let written = tenancy::within(inside, async || {
        Payment::query()
            .filter(Payment::booking_id.eq(booking.id))
            .count()
            .await
    })
    .await?;
    assert_eq!(written, 1);

    // A guest who paid online comes back in many tabs, while the job asks too. The provider's money counts once...
    let (paid_trip, page) = tenancy::within(inside, async || {
        let trip = trip(inside).await?;
        let booking = create!(Booking::factory() { departure: &trip }).await?;
        create!(Guest::factory().lead() {
            booking: &booking,
            held_until: laravel::now().timestamp() + 1.hour()
        })
        .await?;
        let page = create!(OnlinePayment::factory() { booking_id: booking.id }).await?;

        Ok((trip, page))
    })
    .await?;
    let answer = |number: &str| {
        json!({ "data": { "attributes": { "status": "active", "payments": [
            { "id": number, "attributes": { "status": "paid", "amount": 250_000, "currency": "PHP" } }
        ] } } })
    };
    let _http = client::fake()
        .with("api.paymongo.com/v1/checkout_sessions/cs_1", answer("pay_1"))
        .with("api.paymongo.com/v1/checkout_sessions/cs_2", answer("pay_2"))
        .with("api.paymongo.com/*", json!({ "data": [], "has_more": false }));
    let counted = async |number: &str| {
        tenancy::within(inside, async || {
            Payment::query().filter(Payment::reference.eq(number)).count().await
        })
        .await
    };
    stream::iter((0..PEOPLE).map(|_| tenancy::within(inside, async || online_payments::check(page.id).await)))
        .buffer_unordered(PEOPLE)
        .try_collect::<Vec<_>>()
        .await?;
    assert_eq!((counted("pay_1").await?, taken(inside, &paid_trip).await?), (1, 1));

    // The daily check finds money that we missed, while others ask for it too...
    tenancy::within(inside, async || {
        create!(OnlinePayment::factory() {
            payment_account_id: page.payment_account_id,
            booking_id: page.booking_id,
            provider_reference: "cs_2",
            status: OnlinePaymentStatus::Closed,
        })
        .await
    })
    .await?;
    stream::iter((0..PEOPLE).map(|_| payment_matching::run(company.id)))
        .buffer_unordered(PEOPLE)
        .try_collect::<Vec<_>>()
        .await?;
    assert_eq!(counted("pay_2").await?, 1);

    // One discount is left, and everyone wants it for a trip of their own, so the lock on a trip can't help...
    let trips = tenancy::within(inside, async || {
        create!(AffiliateCode {
            code: "PROMO",
            discount: (Discount {
                kind: DiscountKind::Percent,
                amount: 10
            }),
            max_bookings: 1
        })
        .await?;
        let mut trips = Vec::new();

        for _ in 0..PEOPLE {
            trips.push(trip(inside).await?);
        }

        Ok(trips)
    })
    .await?;
    stream::iter(trips.iter().map(|trip| book(&app, trip, &manager, Some("PROMO"))))
        .buffer_unordered(PEOPLE)
        .collect::<Vec<bool>>()
        .await;
    let discounted = tenancy::within(inside, async || {
        Booking::query()
            .filter(Booking::code_discount.is_not_null())
            .count()
            .await
    })
    .await?;
    assert_eq!(discounted, 1);

    a_voucher_never_pays_twice(&app, inside, &manager).await?;
    a_boat_is_never_given_twice(&app, inside, &manager).await?;
    a_van_is_never_given_twice(inside).await
}

/// Everyone pays for a booking of their own with the same gift voucher, so the lock on a trip can't help. The voucher is
/// worth two of the bookings and a part of a third.
async fn a_voucher_never_pays_twice(app: &Application, inside: Tenant, manager: &User) -> laravel::Result<()> {
    for round in 0..ROUNDS {
        let (voucher, bookings) = tenancy::within(inside, async || {
            let voucher = create!(GiftVoucher::factory() { amount_centavos: 600_000 }).await?;
            let mut bookings = Vec::new();

            for _ in 0..PEOPLE {
                let booking = create!(Booking::factory() { departure: &trip(inside).await? }).await?;
                create!(Guest::factory().lead() {
                    booking: &booking,
                    held_until: laravel::now().timestamp() + 1.hour()
                })
                .await?;
                bookings.push(booking);
            }

            Ok((voucher, bookings))
        })
        .await?;
        stream::iter(bookings.iter().map(|booking| {
            app.post(format!("/bookings/{}/voucher-payments", booking.id))
                .json(json!({ "code": voucher.code }))
                .acting_as(manager)
                .into_future()
        }))
        .buffer_unordered(PEOPLE)
        .collect::<Vec<_>>()
        .await;
        let (used, paid, returned) = tenancy::within(inside, async || {
            let paid = Payment::query()
                .filter(Payment::gift_voucher_id.eq(voucher.id))
                .get()
                .await?;
            let used = GiftVoucher::find_or_fail(voucher.id).await?.used_centavos;

            Ok((
                used,
                paid.iter().map(|payment| payment.amount_centavos).sum::<i64>(),
                paid,
            ))
        })
        .await?;
        assert_eq!((used, paid, returned.len()), (600_000, 600_000, 3), "round {round}");

        // The office puts it all back, while others press the button too...
        stream::iter((0..PEOPLE).map(|person| {
            let payment = &returned[person % 3];

            app.post(format!("/bookings/{}/voucher-refunds", payment.booking_id))
                .json(json!({ "amount_centavos": payment.amount_centavos }))
                .acting_as(manager)
                .into_future()
        }))
        .buffer_unordered(PEOPLE)
        .collect::<Vec<_>>()
        .await;
        let left = tenancy::within(inside, async || {
            Ok(GiftVoucher::find_or_fail(voucher.id).await?.left_centavos())
        })
        .await?;
        assert_eq!(left, 600_000, "round {round}");
    }

    // One transfer is typed for a booking and for a voucher at the same moment. It counts for one of them...
    let bookings = tenancy::within(inside, async || {
        create!(PaymentWay::factory() { name: "GCash" }).await?;
        let mut bookings = Vec::new();

        for _ in 0..PEOPLE {
            let booking = create!(Booking::factory() { departure: &trip(inside).await? }).await?;
            Guest::factory().lead().for_(Guest::booking, &booking).create().await?;
            bookings.push(booking);
        }

        Ok(bookings)
    })
    .await?;
    let today = philippine_time::today()?;
    stream::iter(bookings.iter().enumerate().map(|(person, booking)| {
        let (path, form) = if person % 2 == 0 {
            (
                "/vouchers".to_owned(),
                json!({ "way": "GCash", "amount_centavos": 100_000, "paid_on": today, "payment_number": "RACE 1",
                    "buyer_name": "Ben Reyes", "buyer_email": "ben@example.com" }),
            )
        } else {
            (
                format!("/bookings/{}/payments", booking.id),
                json!({ "way": "GCash", "amount_centavos": 100_000, "paid_on": today, "reference": "RACE 1" }),
            )
        };

        app.post(path).json(form).acting_as(manager).into_future()
    }))
    .buffer_unordered(PEOPLE)
    .collect::<Vec<_>>()
    .await;
    let written = tenancy::within(inside, async || {
        Ok(Payment::query().filter(Payment::reference.eq("RACE 1")).count().await?
            + GiftVoucher::query()
                .filter(GiftVoucher::payment_number.eq("RACE 1"))
                .count()
                .await?)
    })
    .await?;
    assert_eq!(written, 1);

    Ok(())
}

/// Groups book the same boat for the same day, while the office gives it to a shared trip. The groups choose between two
/// trips, so only the lock on the boat can help, and not the one on a trip.
async fn a_boat_is_never_given_twice(app: &Application, inside: Tenant, manager: &User) -> laravel::Result<()> {
    let day = philippine_time::today()? + 60.days();

    for round in 0..ROUNDS {
        let (boat, packages, shared) = tenancy::within(inside, async || {
            db::query!("UPDATE companies SET rents_boats = true").update().await?;
            let boat = Vehicle::factory().offered().create().await?;
            let trips = [
                create!(BoatTrip::factory() { vehicle: &boat }).await?,
                create!(BoatTrip::factory() { vehicle: &boat }).await?,
            ];
            let shared = create!(Departure::factory().status(DepartureStatus::Scheduled) {
                departs_on: day,
                decision_on: day
            })
            .await?;

            Ok((boat, trips.map(|trip| trip.tour_package_id), shared))
        })
        .await?;
        let group = async |person: usize| {
            tenancy::within(inside, async || {
                let trip = boats::plan(None, boat.id, packages[person % 2], day).await?;
                let booking = create!(Booking::factory() { departure: &trip }).await?;
                seats::reserve(&trip, 1, None).await?;
                create!(Guest::factory().lead().confirmed() { booking: &booking }).await
            })
            .await
            .is_ok()
        };
        let give_away = async {
            if round % 2 == 0 {
                return;
            }

            app.put(format!("/departures/{}/vehicles", shared.id))
                .json(json!({ "vehicle_ids": [boat.id] }))
                .acting_as(manager)
                .await;
        };
        let groups = stream::iter((0..PEOPLE).map(group))
            .buffer_unordered(PEOPLE)
            .collect::<Vec<bool>>();
        let (groups, ()) = task::join!(groups, give_away);
        let is_shared = tenancy::within(inside, async || {
            Departure::query()
                .filter(Departure::id.eq(shared.id))
                .has_where(Departure::vehicles, Vehicle::id.eq(boat.id))
                .exists()
                .await
        })
        .await?;
        assert_eq!(
            groups.into_iter().filter(|got| *got).count() + usize::from(is_shared),
            1
        );
    }

    Ok(())
}

/// Guests book two rides that share one van, at times that overlap. Each ride has a package of its own, so only the lock
/// on the van can help.
async fn a_van_is_never_given_twice(inside: Tenant) -> laravel::Result<()> {
    let day = philippine_time::today()? + 60.days();

    for _ in 0..ROUNDS {
        let packages = tenancy::within(inside, async || {
            db::query!("UPDATE companies SET rents_vans = true").update().await?;
            let van = create!(Vehicle::factory() { kind: VehicleKind::Road }).await?;
            let mut packages = Vec::new();

            for _ in 0..2 {
                let ride = Ride::factory().create().await?;
                ride.vehicles().attach(&van).await?;
                packages.push(ride.tour_package_id);
            }

            Ok(packages)
        })
        .await?;
        let guest = async |person: usize| {
            tenancy::within(inside, async || {
                let time = ["08:00", "11:30"][person % 2];
                let trip = rides::plan(None, packages[person % 2], day, time, 1).await?;
                let booking = create!(Booking::factory() { departure: &trip }).await?;
                seats::reserve(&trip, 1, None).await?;
                create!(Guest::factory().lead().confirmed() { booking: &booking }).await
            })
            .await
            .is_ok()
        };
        let got = stream::iter((0..PEOPLE).map(guest))
            .buffer_unordered(PEOPLE)
            .collect::<Vec<bool>>()
            .await;
        assert_eq!(got.into_iter().filter(|got| *got).count(), 1);
    }

    Ok(())
}

async fn trip(inside: Tenant) -> laravel::Result<Departure> {
    tenancy::within(inside, async || {
        create!(Departure::factory().status(DepartureStatus::Scheduled) { min_pax: 1, capacity: 1 }).await
    })
    .await
}

async fn taken(inside: Tenant, trip: &Departure) -> laravel::Result<i64> {
    tenancy::within(inside, async || Ok(seats::taken_on(trip).await?.total())).await
}

/// How many of these people got a seat.
async fn book_at_once(app: &Application, trip: &Departure, manager: &User, people: usize) -> usize {
    let answers: Vec<bool> = stream::iter((0..people).map(|_| book(app, trip, manager, None)))
        .buffer_unordered(people)
        .collect()
        .await;

    answers.into_iter().filter(|sold| *sold).count()
}

/// Whether this person got the seat.
async fn book(app: &Application, trip: &Departure, manager: &User, code: Option<&str>) -> bool {
    let response = app
        .post(format!("/departures/{}/bookings", trip.id))
        .json(json!({
            "source": "walk_in",
            "seats": [{ "rate_name": null, "count": 1 }],
            "last_name": "Reyes",
            "contact_number": "+63 917 555 0101",
            "status": "held",
            "affiliate_code": code,
        }))
        .acting_as(manager)
        .await;
    assert!(!response.status().is_server_error(), "{}", response.status());

    response
        .header("location")
        .is_some_and(|location| location.contains("/bookings/"))
}
