use app::actions::guest_details;
use app::models::{BirthDate, Booking, Departure, DepartureStatus, Guest, Role, TourPackage, User};
use app::testing::red_carabao;
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines.
struct Office {
    manager: User,
    package: TourPackage,
}

async fn office(app: &Application) -> laravel::Result<Office> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);

    Ok(Office {
        manager: create!(User::factory() { name: "Marco" }).await?,
        package: create!(TourPackage::factory().published() { slug: "bohol-day-tour" }).await?,
    })
}

impl Office {
    async fn trip(&self, day: Date, status: DepartureStatus) -> laravel::Result<Departure> {
        create!(Departure::factory().status(status) {
            tour_package: &self.package,
            departs_on: day,
            decision_on: day,
        })
        .await
    }

    async fn customers(&self, app: &Application, search: &str) -> AssertablePage {
        app.get(format!("/customers?search={search}"))
            .acting_as(&self.manager)
            .await
            .assert_ok()
            .assert_inertia()
    }
}

async fn lead(trip: &Departure, last_name: &str, email: Option<&str>, number: Option<&str>) -> laravel::Result<Guest> {
    let booking = create!(Booking::factory() { departure: trip }).await?;

    create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "Emma",
        last_name: last_name,
        email: email.map(str::to_owned),
        contact_number: number.map(str::to_owned),
    })
    .await
}

#[laravel::test]
async fn someone_who_booked_before_is_recognised(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let past = office.trip(date(2026, 12, 10), DepartureStatus::Completed).await?;
    let coming = office.trip(date(2027, 1, 20), DepartureStatus::Scheduled).await?;
    let first = lead(&past, "Müller", Some("Emma@example.com"), None).await?;
    let second = lead(&coming, "Müller", Some("emma@example.com"), Some("+49 151 555 0101")).await?;
    // Two bookings by phone from the same number, written in two ways...
    lead(&past, "Cruz", None, Some("+63 917 555 0144")).await?;
    let by_phone = lead(&coming, "Cruz", None, Some("+63917-555-0144")).await?;
    let booking = Booking::find_or_fail(second.booking_id).await?;
    create!(Guest::factory().confirmed() { booking: &booking, last_name: "Schmidt", email: "ben@example.com" }).await?;

    office
        .customers(&app, "")
        .await
        .component("customers/Index")
        .has_count("customers.data", 2)
        .equals("customers.data.0.id", by_phone.id)
        .equals("customers.data.1.id", second.id)
        .equals(
            "customers.data.1.trips",
            json!({ "bookings": 2, "travelled": 1, "last_on": "2026-12-10", "next_on": "2027-01-20" }),
        );

    for (search, found) in [
        ("emma@", second.id),
        ("m%C3%BCller", second.id),
        ("0917%20555%200144", by_phone.id),
    ] {
        office
            .customers(&app, search)
            .await
            .has_count("customers.data", 1)
            .equals("customers.data.0.id", found);
    }

    // The page of either guest shows both bookings...
    for guest in [&first, &second] {
        app.get(format!("/customers/{}", guest.id))
            .acting_as(&office.manager)
            .await
            .assert_ok()
            .assert_inertia()
            .component("customers/Show")
            .has_count("bookings.data", 2)
            .equals("bookings.data.0.id", second.booking_id)
            .equals("bookings.data.1.id", first.booking_id);
    }

    app.get(format!("/bookings/{}", second.booking_id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("customer.other_bookings", 1);

    Ok(())
}

#[laravel::test]
async fn a_new_booking_starts_with_their_details(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let past = office.trip(date(2026, 12, 10), DepartureStatus::Completed).await?;
    let coming = office.trip(date(2027, 1, 20), DepartureStatus::Scheduled).await?;
    let booking = create!(Booking::factory() { departure: &past }).await?;
    let known = create!(Guest::factory().lead().confirmed() {
        booking: &booking,
        first_name: "Emma",
        last_name: "Müller",
        email: "emma@example.com",
        nationality: "DE",
        birthday: BirthDate(date(1990, 5, 4)),
        address: "1 Hauptstraße, Berlin",
        whatsapp_number: "+49 151 555 0101",
    })
    .await?;

    app.get(format!("/bookings/create?customer={}", known.id))
        .acting_as(&office.manager)
        .await
        .assert_inertia()
        .equals("customer.name", "Emma Müller");
    app.get(format!(
        "/departures/{}/bookings/create?customer={}",
        coming.id, known.id
    ))
    .acting_as(&office.manager)
    .await
    .assert_inertia()
    .equals("customer.email", "emma@example.com")
    .equals("customer.last_name", "Müller");

    // Someone else's name over it means someone else's details...
    for (last_name, nationality) in [("Müller", Some("DE")), ("Schmidt", None)] {
        app.post(format!("/departures/{}/bookings", coming.id))
            .acting_as(&office.manager)
            .json(json!({
                "source": "phone",
                "seats": [{ "rate_name": null, "count": 1 }],
                "first_name": "Emma",
                "last_name": last_name,
                "email": "emma@example.com",
                "status": "confirmed",
                "customer_id": known.id,
            }))
            .await
            .assert_redirect();

        let guest = Guest::query().order_by(Guest::id.desc()).first_or_fail().await?;
        assert_eq!(guest.last_name.as_deref(), Some(last_name));
        assert_eq!(guest.nationality.as_deref(), nationality);
        assert_eq!(guest.birthday.is_some(), nationality.is_some());
        assert_eq!(guest.address.is_some(), nationality.is_some());
    }

    Ok(())
}

#[laravel::test]
async fn a_customer_goes_with_their_details(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let admin = create!(User::factory().admin() { email: "ana@example.com" }).await?;
    let past = office.trip(date(2026, 12, 10), DepartureStatus::Completed).await?;
    let guest = lead(&past, "Müller", Some("emma@example.com"), Some("+49 151 555 0101")).await?;

    guest_details::delete(&admin, "emma@example.com").await?;

    office.customers(&app, "").await.has_count("customers.data", 0);
    app.get(format!("/customers/{}", guest.id))
        .acting_as(&office.manager)
        .await
        .assert_not_found();

    let field = create!(User::factory() { role: Role::FieldStaff, email: "fe@example.com" }).await?;
    app.get("/customers").acting_as(&field).await.assert_forbidden();

    Ok(())
}
