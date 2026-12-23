use app::jobs::SendReminders;
use app::mail::GuestMail;
use app::models::{
    AuditAction, AuditLog, Booking, Departure, DepartureStatus, Guest, PickupPlace, Role, TourPackage, User,
};
use app::testing::red_carabao;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines. The trip leaves on 4 January at 6:00.
/// It stops at Alona Beach 60 minutes before, and at the mall 25 minutes before.
struct Site {
    package: TourPackage,
    trip: Departure,
    marco: User,
    mail: MailFake,
}

fn place(name: &str, minutes_before: i32) -> PickupPlace {
    PickupPlace {
        name: name.to_owned(),
        minutes_before,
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
        slug: "bohol-day-tour",
        base_price_centavos: 100_000,
        pickup_places: vec![place("The mall", 25), place("Alona Beach", 60)],
    })
    .await?;
    let trip = create!(Departure::factory().status(DepartureStatus::Confirmed) {
        tour_package: &package,
        departs_on: date(2027, 1, 4),
        decision_on: date(2027, 1, 4),
        departure_time: "06:00",
    })
    .await?;

    Ok(Site {
        package,
        trip,
        marco: User::factory().create().await?,
        mail: mail::fake(),
    })
}

impl Site {
    /// A confirmed booking of this many guests.
    async fn booked(&self, last_name: &str, guests: usize, place: Option<&str>) -> laravel::Result<Booking> {
        let booking = create!(Booking::factory() {
            departure: &self.trip,
            pickup_place: place.map(str::to_owned),
        })
        .await?;
        create!(Guest::factory().lead().confirmed() {
            booking: &booking,
            first_name: None::<String>,
            last_name: last_name,
            email: format!("{}@example.com", last_name.to_lowercase()),
            contact_number: "+63 917 555 0101",
        })
        .await?;

        for _ in 1..guests {
            create!(Guest::factory().confirmed() { booking: &booking, last_name: "Other" }).await?;
        }

        Ok(booking)
    }
}

#[laravel::test]
async fn a_guest_chooses_where_they_wait(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let page = app.get(format!("/book/{}", site.trip.id)).await;
    let mut offer = String::new();
    page.assert_inertia()
        .equals(
            "pickups",
            json!([
                { "place": "Alona Beach", "day": "2027-01-04", "time": "05:00" },
                { "place": "The mall", "day": "2027-01-04", "time": "05:35" },
            ]),
        )
        .satisfies("offer", |shown: String| {
            offer = shown;
            true
        });
    let form = |place: &str| {
        json!({
            "guests": [{
                "last_name": "Santos",
                "birthday": "1990-05-04",
                "nationality": "PH",
                "address": "12 Mabini Street, Cebu City",
                "email": "maya@example.com",
                "contact_number": "+63 917 555 0101",
            }],
            "emergency_contact_name": "Rosa Santos",
            "emergency_contact_number": "+63 917 555 0144",
            "pickup_place": place,
            "accepts_terms": true,
            "offer": offer,
            "total_centavos": 100_000,
        })
    };

    app.post(format!("/book/{}", site.trip.id))
        .json(form("My own hotel"))
        .await
        .assert_invalid(&["pickup_place"]);
    let sent = app.post(format!("/book/{}", site.trip.id)).json(form("The mall")).await;
    sent.assert_redirect_to("/booked");
    app.get("/booked")
        .with_cookies_from(&sent)
        .await
        .assert_inertia()
        .equals("pickup.time", "05:35");

    let booking = Booking::query().first_or_fail().await?;
    assert_eq!(booking.pickup_place.as_deref(), Some("The mall"));

    Ok(())
}

#[laravel::test]
async fn staff_see_who_waits_where_in_order(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    site.booked("Reyes", 2, Some("The mall")).await?;
    site.booked("Santos", 3, Some("Alona Beach")).await?;
    site.booked("Cruz", 1, Some("The mall")).await?;
    site.booked("Walker", 2, None).await?;
    let fe = create!(User::factory() { role: Role::FieldStaff, email: "fe@example.com" }).await?;
    site.trip.staff().attach(&fe).await?;

    for (path, user) in [("guests", &site.marco), ("check-in", &fe)] {
        app.get(format!("/departures/{}/{path}", site.trip.id))
            .acting_as(user)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("pickups.stops", 2)
            .equals("pickups.stops.0.pickup.place", "Alona Beach")
            .equals("pickups.stops.0.pickup.time", "05:00")
            .equals("pickups.stops.0.guests", 3)
            .equals("pickups.stops.1.guests", 3)
            .equals("pickups.stops.1.parties.0.name", "Reyes")
            .equals("pickups.stops.1.parties.1.name", "Cruz")
            .equals("pickups.coming_alone", 2);
    }

    let export = app
        .get(format!("/departures/{}/guests/export", site.trip.id))
        .acting_as(&site.marco)
        .await
        .text();
    assert_eq!(export.matches(r#""Alona Beach","05:00""#).count(), 3, "{export}");

    Ok(())
}

#[laravel::test]
async fn the_reminder_tells_each_guest_their_own_place_and_time(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    site.booked("Reyes", 1, Some("The mall")).await?;
    site.booked("Walker", 1, None).await?;

    app.job(SendReminders).await.assert_succeeded();

    for (address, is_in, is_not_in) in [
        (
            "reyes@example.com",
            "The mall, Monday, January 4, 2027, 5:35 AM Philippine time",
            "Tagbilaran Pier",
        ),
        ("walker@example.com", "Tagbilaran Pier", "The mall"),
    ] {
        site.mail.assert_sent_where::<GuestMail>(|sent| {
            let html = sent.html().unwrap();
            sent.has_to(address) && html.contains(is_in) && !html.contains(is_not_in)
        });
    }

    Ok(())
}

#[laravel::test]
async fn the_time_moves_along_with_the_trip(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let booking = site.booked("Reyes", 1, Some("Alona Beach")).await?;
    let mut trip = site.trip.clone();
    update!(trip {
        departure_time: "00:30"
    })
    .await?;
    let pickup = async |app: &Application| {
        app.get(format!("/bookings/{}", booking.id))
            .acting_as(&site.marco)
            .await
            .assert_ok()
            .assert_inertia()
    };

    pickup(&app)
        .await
        .equals("pickup.day", "2027-01-03")
        .equals("pickup.time", "23:30");

    // The office stops going there, so someone has to call them...
    let mut package = site.package.clone();
    update!(package {
        pickup_places: vec![place("The mall", 25)]
    })
    .await?;
    pickup(&app)
        .await
        .equals("pickup", json!({ "place": "Alona Beach", "day": null, "time": null }));

    let save = async |app: &Application, place: Option<&str>| {
        app.put(format!("/bookings/{}", booking.id))
            .json(json!({ "source": "phone", "pickup_place": place }))
            .acting_as(&site.marco)
            .await
    };
    save(&app, Some("Alona Beach")).await.assert_redirect();
    save(&app, Some("The mall")).await.assert_redirect();
    save(&app, Some("Alona Beach")).await.assert_invalid(&["pickup_place"]);

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    assert_eq!(entry.action, AuditAction::BookingUpdated);
    assert_eq!(entry.before.unwrap()["pickup_place"], "Alona Beach");
    assert_eq!(entry.after.unwrap()["pickup_place"], "The mall");

    Ok(())
}
