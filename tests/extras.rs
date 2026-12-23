use app::actions::move_requests::total_with;
use app::mail::GuestMail;
use app::models::{
    AuditAction, AuditLog, Booking, Departure, DepartureStatus, Discount, DiscountKind, Extra, ExtraPer, FeeStep,
    Guest, TourPackage, User,
};
use app::testing::red_carabao;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines. The trip is on 11 January and costs
/// ₱3,500, a kayak ₱500 for one guest and a private boat ₱4,000 for everyone. Cancelling costs half.
struct Site {
    package: TourPackage,
    trip: Departure,
    marco: User,
    mail: MailFake,
}

fn extra(name: &str, pesos: i64, per: ExtraPer) -> Extra {
    Extra {
        name: name.to_owned(),
        price_centavos: pesos * 100,
        per,
    }
}

async fn site(app: &Application) -> laravel::Result<Site> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        takes_online_bookings: true
    })
    .await?;
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        extras: vec![extra("Kayak", 500, ExtraPer::Guest), extra("Private boat", 4_000, ExtraPer::Booking)],
        cancellation_fees: vec![FeeStep { days_before: 0, percent: 50 }],
    })
    .await?;
    let trip = create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: &package,
        departs_on: date(2027, 1, 11),
        decision_on: date(2027, 1, 11),
        capacity: 10,
    })
    .await?;

    Ok(Site {
        package,
        trip,
        marco: User::factory().create().await?,
        mail: mail::fake(),
    })
}

fn guest(first_name: &str, extras: &[&str]) -> Value {
    json!({
        "first_name": first_name,
        "last_name": "Santos",
        "birthday": "1990-05-04",
        "nationality": "PH",
        "address": "12 Mabini Street, Cebu City",
        "email": "maya@example.com",
        "contact_number": "+63 917 555 0101",
        "rate_name": null,
        "extras": extras,
    })
}

impl Site {
    async fn offer(&self, app: &Application) -> String {
        let mut offer = String::new();
        app.get(format!("/book/{}", self.trip.id))
            .await
            .assert_inertia()
            .satisfies("offer", |shown: String| {
                offer = shown;
                true
            });

        offer
    }

    async fn book(&self, app: &Application, guests: Value, pesos: i64) -> TestResponse {
        let offer = self.offer(app).await;
        self.book_with(app, guests, pesos, &offer).await
    }

    async fn book_with(&self, app: &Application, guests: Value, pesos: i64, offer: &str) -> TestResponse {
        app.post(format!("/book/{}", self.trip.id))
            .json(json!({
                "guests": guests,
                "emergency_contact_name": "Rosa Santos",
                "emergency_contact_number": "+63 917 555 0144",
                "accepts_terms": true,
                "offer": offer,
                "total_centavos": pesos * 100,
            }))
            .await
    }

    /// Maya with a kayak and the boat, and Ben with a kayak.
    async fn booked(&self, app: &Application) -> laravel::Result<Booking> {
        self.book(
            app,
            json!([guest("Maya", &["Kayak", "Private boat"]), guest("Ben", &["Kayak"])]),
            12_000,
        )
        .await
        .assert_valid(&[])
        .assert_redirect();

        now().await
    }

    async fn choose(&self, app: &Application, booking: &Booking, name: &str, extras: &[&str]) -> TestResponse {
        let id = named(booking, name).id;

        app.put(format!("/bookings/{}/guests/{id}/extras", booking.id))
            .json(json!({ "names": extras }))
            .acting_as(&self.marco)
            .await
    }
}

async fn now() -> laravel::Result<Booking> {
    Booking::query().with(Booking::guests).first_or_fail().await
}

fn named<'a>(booking: &'a Booking, name: &str) -> &'a Guest {
    booking
        .guests
        .iter()
        .find(|guest| guest.first_name.as_deref() == Some(name))
        .unwrap()
}

fn names(guest: &Guest) -> Vec<&str> {
    guest.extras.iter().map(|extra| extra.name.as_str()).collect()
}

#[laravel::test]
async fn a_customer_adds_extras_and_pays_the_total_they_saw(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;

    site.book(&app, json!([guest("Maya", &["Submarine"])]), 3_500)
        .await
        .assert_invalid(&["extras"]);
    // The boat is for everyone, so nobody pays for it twice...
    site.book(
        &app,
        json!([guest("Maya", &["Private boat"]), guest("Ben", &["Private boat"])]),
        15_000,
    )
    .await
    .assert_invalid(&["extras"]);
    site.book(&app, json!([guest("Maya", &["Kayak"])]), 3_500)
        .await
        .assert_invalid(&["status"]);
    app.assert_database_count("bookings", 0).await;

    let booking = site.booked(&app).await?;
    assert_eq!(booking.total(), 1_200_000);
    assert_eq!(names(named(&booking, "Maya")), ["Kayak", "Private boat"]);
    assert_eq!(names(named(&booking, "Ben")), ["Kayak"]);
    site.mail.assert_sent_where::<GuestMail>(|sent| {
        let html = sent.html().unwrap_or_default();

        html.contains("Kayak × 2, Private boat") && html.contains("₱12,000.00")
    });

    Ok(())
}

#[laravel::test]
async fn a_new_price_of_an_extra_is_shown_before_anyone_books(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let old = site.offer(&app).await;
    update!(site.package {
        extras: vec![extra("Kayak", 600, ExtraPer::Guest)]
    })
    .await?;

    site.book_with(&app, json!([guest("Maya", &["Kayak"])]), 4_100, &old)
        .await
        .assert_invalid(&["status"]);
    site.book(&app, json!([guest("Maya", &["Kayak"])]), 4_100)
        .await
        .assert_valid(&[]);

    Ok(())
}

#[laravel::test]
async fn extras_count_in_the_fee_and_the_new_total_but_not_in_a_discount(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let mut booking = site.booked(&app).await?;
    update!(booking {
        code_discount: Discount {
            kind: DiscountKind::Percent,
            amount: 10,
        }
    })
    .await?;

    let booking = now().await?;
    assert_eq!(booking.total(), 1_200_000 - 2 * 35_000);
    assert_eq!(total_with(&booking, &booking.rates), booking.total());

    for guest in booking.guests.iter() {
        let mut guest = guest.clone();
        update!(guest {
            confirmed_at: laravel::now(),
            held_until: None::<Timestamp>
        })
        .await?;
    }

    // Half of ₱3,500 less ₱350, with a kayak and the boat for Maya...
    app.post(format!("/bookings/{}/cancellation", booking.id))
        .json(json!({ "asked_on": "2027-01-01", "reason": "Ill" }))
        .acting_as(&site.marco)
        .await
        .assert_redirect();
    let booking = now().await?;
    assert_eq!(named(&booking, "Maya").cancellation_fee_centavos, Some(382_500));
    assert_eq!(named(&booking, "Ben").cancellation_fee_centavos, Some(182_500));

    Ok(())
}

#[laravel::test]
async fn the_office_changes_extras_and_old_ones_keep_their_price(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let booking = site.booked(&app).await?;
    update!(site.package {
        extras: vec![extra("Lunch", 300, ExtraPer::Guest), extra("Kayak", 900, ExtraPer::Guest)]
    })
    .await?;

    let agent = User::factory().agent().create().await?;
    app.put(format!(
        "/bookings/{}/guests/{}/extras",
        booking.id,
        named(&booking, "Ben").id
    ))
    .json(json!({ "names": [] }))
    .acting_as(&agent)
    .await
    .assert_forbidden();

    // The page still offers the boat to Maya, because she has it...
    app.get(format!(
        "/bookings/{}/guests/{}/edit",
        booking.id,
        named(&booking, "Maya").id
    ))
    .acting_as(&site.marco)
    .await
    .assert_inertia()
    .has_count("extras", 3)
    .equals("extras.0.price_centavos", 50_000)
    .equals("extras.2.name", "Lunch");
    site.choose(&app, &booking, "Ben", &["Private boat"])
        .await
        .assert_invalid(&["extras"]);
    site.choose(&app, &booking, "Ben", &["Kayak", "Lunch"])
        .await
        .assert_valid(&[]);

    let booking = now().await?;
    assert_eq!(booking.total(), 1_230_000);
    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::GuestUpdated);
    assert_eq!(entry.after.unwrap()["extras"][1]["name"], "Lunch");

    // Once it is gone, it comes back at the price of today...
    site.choose(&app, &booking, "Ben", &[]).await.assert_valid(&[]);
    site.choose(&app, &booking, "Ben", &["Kayak"]).await.assert_valid(&[]);
    assert_eq!(named(&now().await?, "Ben").extras_centavos(), 90_000);

    let mut trip = site.trip.clone();
    update!(trip {
        status: DepartureStatus::Completed
    })
    .await?;
    site.choose(&app, &booking, "Ben", &[])
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn what_is_for_everyone_goes_with_the_lead_guest(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let booking = site.booked(&app).await?;

    app.put(format!(
        "/bookings/{}/guests/{}/lead",
        booking.id,
        named(&booking, "Ben").id
    ))
    .json(json!({}))
    .acting_as(&site.marco)
    .await
    .assert_valid(&[]);

    let after = now().await?;
    assert_eq!(names(named(&after, "Maya")), ["Kayak"]);
    assert_eq!(names(named(&after, "Ben")), ["Kayak", "Private boat"]);
    assert_eq!(after.total(), booking.total());

    Ok(())
}

#[laravel::test]
async fn the_guest_list_says_what_to_bring(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    site.booked(&app).await?;

    app.get(format!("/departures/{}/guests?held=true", site.trip.id))
        .acting_as(&site.marco)
        .await
        .assert_inertia()
        .equals("extras.0", json!({ "name": "Kayak", "count": 2 }))
        .equals("extras.1", json!({ "name": "Private boat", "count": 1 }))
        .equals("bookings.0.guests.1.extras", json!(["Kayak"]));
    // Nobody is confirmed yet...
    app.get(format!("/departures/{}/guests", site.trip.id))
        .acting_as(&site.marco)
        .await
        .assert_inertia()
        .has_count("extras", 0);
    let csv = app
        .get(format!("/departures/{}/guests/export?held=true", site.trip.id))
        .acting_as(&site.marco)
        .await
        .text();
    assert!(csv.contains("Kayak, Private boat"), "{csv}");

    Ok(())
}

#[laravel::test]
async fn each_extra_of_a_package_has_its_own_name(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let mut form = json!({
        "title": "Bohol Day Tour",
        "summary": "Hills and a river",
        "meeting_point": "Tagbilaran Pier",
        "departure_time": "08:00",
        "slug": site.package.slug,
        "itinerary": [{ "title": "Hills", "description": null }],
        "inclusions": [],
        "exclusions": [],
        "base_price_centavos": 350_000,
        "extra_rates": [],
        "extras": [
            { "name": "Kayak", "price_centavos": 50_000, "per": "guest" },
            { "name": "kayak", "price_centavos": 90_000, "per": "booking" },
        ],
        "downpayment_type": "percent",
        "downpayment_percent": 30,
        "non_refundable_centavos": 0,
        "min_pax": 1,
        "max_pax": 10,
        "booking_cutoff_hours": 24,
        "decision_days": 7,
    });
    let save = async |form: &Value| {
        app.put(format!("/packages/{}", site.package.id))
            .json(form)
            .acting_as(&site.marco)
            .await
    };

    save(&form).await.assert_invalid(&["extras"]);
    form["extras"][1]["name"] = json!("Private boat");
    save(&form).await.assert_valid(&[]);
    let package = TourPackage::find_or_fail(site.package.id).await?;
    assert_eq!(package.extras[1], extra("Private boat", 900, ExtraPer::Booking));

    // Visitors read the prices before they book...
    app.get(format!("/tours/{}", package.slug))
        .await
        .assert_inertia()
        .equals("tour.extras.0.name", "Kayak");

    Ok(())
}
