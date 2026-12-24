use app::mail::{ConfirmNews, GuestMail, StaffAlert};
use app::models::{
    AffiliateCode, BirthDate, Booking, BookingSource, Company, Departure, DepartureStatus, Discount, DiscountKind,
    ExtraRate, Guest, ItineraryDay, PackagePhoto, PackageStatus, Post, SeatState, TourPackage, User,
};
use app::testing::{isla_verde, red_carabao};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::Value;

/// Every test starts on 1 January 2027, at 9 in the morning in the Philippines. The trip is on 11 January and costs
/// ₱3,500.00, or ₱2,000.00 for a child.
struct Site {
    company: Company,
    package: TourPackage,
    trip: Departure,
    mail: MailFake,
}

async fn site(app: &Application) -> laravel::Result<Site> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        takes_online_bookings: true,
        contact_email: "office@red-carabao.test",
        booking_terms: "Bring a valid ID.",
        cancellation_policy: "Tell us early.",
    })
    .await?;
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
        extra_rates: vec![ExtraRate { name: "Child".into(), price_centavos: 200_000 }],
    })
    .await?;

    Ok(Site {
        company,
        trip: trip(&package, date(2027, 1, 11), 4).await?,
        package,
        mail: mail::fake(),
    })
}

async fn trip(package: &TourPackage, day: Date, capacity: i32) -> laravel::Result<Departure> {
    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: package,
        departs_on: day,
        decision_on: day,
        min_pax: 1,
        capacity: capacity,
    })
    .await
}

fn lead() -> Value {
    json!({
        "first_name": "Maya",
        "last_name": "Santos",
        "birthday": "1990-05-04",
        "nationality": "PH",
        "address": "12 Mabini Street, Cebu City",
        "email": "Maya@Example.com",
        "contact_number": "+63 917 555 0101",
        "rate_name": null,
    })
}

fn child() -> Value {
    json!({ "last_name": "Santos", "birthday": "2018-05-04", "nationality": "PH", "rate_name": "Child" })
}

/// What stands for the prices and terms on the page, or nothing when there is no page.
async fn offer(app: &Application, trip: &Departure) -> String {
    let page = app.get(format!("/book/{}", trip.id)).await;
    let mut offer = String::new();

    if page.status().is_success() {
        page.assert_inertia().satisfies("offer", |shown: String| {
            offer = shown;
            true
        });
    }

    offer
}

/// Book as the page does: with the terms and the total that it shows.
async fn book(app: &Application, trip: &Departure, changes: Value) -> TestResponse {
    let offer = offer(app, trip).await;
    let mut form = json!({
        "guests": [lead(), child()],
        "emergency_contact_name": "Rosa Santos",
        "emergency_contact_number": "+63 917 555 0144",
        "guest_request": "We need a child seat",
        "accepts_terms": true,
        "offer": offer,
        "total_centavos": 550_000,
    });
    form.as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());

    app.post(format!("/book/{}", trip.id)).json(form).await
}

async fn bookings() -> laravel::Result<Vec<Booking>> {
    Booking::query()
        .with(Booking::guests)
        .order_by(Booking::id.asc())
        .get()
        .await
}

#[laravel::test]
async fn a_visitor_finds_only_trips_with_seats_for_everyone(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let later = trip(&site.package, date(2027, 2, 1), 10).await?;
    let draft = create!(TourPackage::factory() { title: "Secret Falls" }).await?;
    trip(&draft, date(2027, 1, 20), 10).await?;

    // None of these can be booked...
    trip(&site.package, date(2027, 1, 2), 10).await?;
    let mut moving = trip(&site.package, date(2027, 1, 12), 10).await?;
    update!(moving { is_moving: true }).await?;
    let mut cancelled = trip(&site.package, date(2027, 1, 13), 10).await?;
    update!(cancelled {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Typhoon"
    })
    .await?;
    let mut unplanned = trip(&site.package, date(2027, 1, 14), 10).await?;
    update!(unplanned {
        status: DepartureStatus::Draft
    })
    .await?;
    let full = trip(&site.package, date(2027, 1, 15), 1).await?;
    create!(Guest::factory().lead() { booking: Booking::factory().for_(Booking::departure, &full) }).await?;

    let page = app.get("/").await;
    page.assert_ok()
        .assert_dont_see("Secret Falls")
        .assert_dont_see("Typhoon");
    page.assert_inertia()
        .component("public/Tours")
        .has_count("tours", 1)
        .has_count("tours.0.dates", 2)
        .equals("tours.0.price_centavos", 350_000)
        .equals("tours.0.dates.0.id", site.trip.id)
        .equals("tours.0.dates.0.seats_left", 4);

    app.get("/?guests=5")
        .await
        .assert_inertia()
        .has_count("tours.0.dates", 1)
        .equals("tours.0.dates.0.id", later.id);
    app.get("/?date=2027-01-12")
        .await
        .assert_inertia()
        .has_count("tours.0.dates", 1)
        .equals("tours.0.dates.0.id", later.id);
    app.get("/?date=2027-03-01")
        .await
        .assert_inertia()
        .has_count("tours", 0);

    // Someone else's old link or a typing mistake still opens the page...
    app.get("/?date=tomorrow&guests=many").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_week_shows_the_price_and_seats_of_each_day(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let mut second = trip(&site.package, date(2027, 1, 11), 9).await?;
    update!(second {
        own_price_centavos: 300_000
    })
    .await?;
    let full = trip(&site.package, date(2027, 1, 12), 1).await?;
    create!(Guest::factory().lead() { booking: Booking::factory().for_(Booking::departure, &full) }).await?;
    let mut private = trip(&site.package, date(2027, 1, 13), 10).await?;
    update!(private {
        is_private: true,
        private_code: "FORONEGROUPONLY"
    })
    .await?;

    // It starts with the first day that someone can book...
    let page = app.get("/").await;
    let page = page.assert_inertia();
    page.has_count("week", 7)
        .equals(
            "week.0",
            json!({ "day": "2027-01-11", "trips": 2, "price_centavos": 300_000, "seats_left": 9, "is_full": false }),
        )
        .equals(
            "week.1",
            json!({ "day": "2027-01-12", "trips": 0, "price_centavos": null, "seats_left": 0, "is_full": true }),
        )
        .equals(
            "week.2",
            json!({ "day": "2027-01-13", "trips": 0, "price_centavos": null, "seats_left": 0, "is_full": false }),
        );

    // ...and a chosen day stands in the middle, but the list starts with that day.
    app.get("/?date=2027-01-12&guests=5")
        .await
        .assert_inertia()
        .equals("week.0.day", "2027-01-09")
        .equals("week.2.trips", 1)
        .equals("week.2.price_centavos", 300_000)
        .has_count("tours", 0);
    app.get("/?date=2027-01-11&guests=10")
        .await
        .assert_inertia()
        .equals("week.3.trips", 0)
        .equals("week.3.seats_left", 9);
    app.get("/?date=2027-01-02")
        .await
        .assert_inertia()
        .equals("week.0.day", "2027-01-01");

    Ok(())
}

#[laravel::test]
async fn a_trip_page_leads_to_booking_for_the_group_and_to_other_trips(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let question = |number: i32| app::models::Question {
        question: format!("Question {number}?"),
        answer: "Yes.".into(),
    };
    update!(site.company { questions: (1..=6).map(question).collect::<Vec<_>>() }).await?;
    let mut secret = trip(&site.package, date(2027, 1, 10), 10).await?;
    update!(secret {
        is_private: true,
        private_code: "FORONEGROUPONLY"
    })
    .await?;
    update!(site.package { place: "Bohol" }).await?;

    for (title, place, day) in [
        ("Siquijor", "Siquijor", 5),
        ("Anda", "Bohol", 20),
        ("Loboc", "Bohol", 19),
    ] {
        let package = create!(TourPackage::factory().published() { title: title, place: place }).await?;
        trip(&package, date(2027, 1, day), 10).await?;
    }

    let full = create!(TourPackage::factory().published() { title: "Full trip" }).await?;
    let full = trip(&full, date(2027, 1, 6), 1).await?;
    create!(Guest::factory().lead() { booking: Booking::factory().for_(Booking::departure, &full) }).await?;

    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .has_count("dates", 1)
        .has_count("others", 3)
        .equals("others.0.title", "Loboc")
        .equals("others.1.title", "Anda")
        .equals("others.2.title", "Siquijor")
        .has_count("questions", 5)
        .equals("has_more_questions", true);

    for (query, guests) in [
        ("", 1),
        ("?guests=3", 3),
        ("?guests=99", 4),
        ("?guests=-2", 1),
        ("?guests=many", 1),
    ] {
        app.get(format!("/book/{}{query}", site.trip.id))
            .await
            .assert_inertia()
            .equals("guests", guests);
    }

    Ok(())
}

#[laravel::test]
async fn the_first_page_shows_the_next_trips_photo_and_the_newest_posts(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    create!(PackagePhoto::factory() { tour_package: &site.package, name: "hills", width: 1200 }).await?;
    for (slug, day) in [("oldest", 1), ("older", 2), ("newer", 3), ("newest", 4)] {
        create!(Post::factory().published() {
            slug: slug,
            published_at: format!("2026-12-0{day}T00:00:00Z").parse::<Timestamp>()?,
        })
        .await?;
    }

    let page = app.get("/").await;
    page.assert_inertia()
        .equals("tours.0.photo.name", "hills")
        .has_count("posts", 3)
        .equals("posts.0.slug", "newest")
        .equals("posts.2.slug", "older");
    // The browser asks for the large photo and the font before the page is drawn...
    page.assert_see("/pictures/hills-960.jpg 960w")
        .assert_see("/fonts/mona-sans");

    app.get(format!("/book/{}", site.trip.id))
        .await
        .assert_inertia()
        .equals("photo.name", "hills");
    app.get("/login")
        .await
        .assert_see("/fonts/instrument-sans")
        .assert_dont_see("/fonts/mona-sans");

    Ok(())
}

#[laravel::test]
async fn a_tour_page_says_why_a_date_cannot_be_booked(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let manager = User::factory().create().await?;
    trip(&site.package, date(2027, 1, 2), 10).await?;
    let mut cancelled = trip(&site.package, date(2027, 1, 13), 10).await?;
    update!(cancelled {
        status: DepartureStatus::Cancelled,
        cancellation_reason: "Boat repair"
    })
    .await?;
    let mut moving = trip(&site.package, date(2027, 1, 14), 10).await?;
    update!(moving { is_moving: true }).await?;
    let full = trip(&site.package, date(2027, 1, 15), 1).await?;
    create!(Guest::factory().lead().confirmed() { booking: Booking::factory().for_(Booking::departure, &full) })
        .await?;
    let held = create!(Booking::factory() { departure: &site.trip }).await?;
    create!(Guest::factory().lead() { booking: &held }).await?;
    create!(Guest::factory().confirmed() { booking: &held }).await?;
    create!(Guest::factory().expired() { booking: &held }).await?;

    let page = app.get("/tours/bohol-day-tour").await;
    page.assert_dont_see("Boat repair");
    let page = page.assert_inertia();
    page.component("public/Tour")
        .equals("is_offered", true)
        .equals("tour.rates.0.price_centavos", 350_000)
        .equals("tour.rates.1.name", "Child")
        .has_count("dates", 5);

    for (index, availability, left) in [
        (0, "closed", 10),
        (1, "open", 2),
        (2, "cancelled", 10),
        (3, "paused", 10),
        (4, "full", 0),
    ] {
        page.equals(&format!("dates.{index}.availability"), availability)
            .equals(&format!("dates.{index}.seats_left"), left);
    }

    // Staff count the same seats...
    app.get(format!("/departures/{}/bookings/create", site.trip.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("seats", json!({ "confirmed": 1, "held": 1 }));

    Ok(())
}

#[laravel::test]
async fn an_archived_trip_says_so_and_a_draft_stays_hidden(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    update!(site.package { status: PackageStatus::Archived }).await?;

    app.get("/tours/bohol-day-tour")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("is_offered", false)
        .has_count("dates", 0);
    app.get(format!("/book/{}", site.trip.id)).await.assert_not_found();

    update!(site.package { status: PackageStatus::Draft }).await?;
    app.get("/tours/bohol-day-tour").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_customer_books_without_an_account(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    book(&app, &site.trip, json!({})).await.assert_redirect_to("/booked");

    let bookings = bookings().await?;
    let [booking] = bookings.as_slice() else {
        panic!("expected one booking");
    };
    assert_eq!(
        (booking.source, booking.state()),
        (BookingSource::Website, SeatState::Held)
    );
    assert_eq!(booking.created_by, None);
    assert_eq!(booking.booking_terms.as_deref(), Some("Bring a valid ID."));
    assert_eq!(booking.terms_accepted_at, Some("2027-01-01T01:00:00Z".parse()?));
    assert_eq!(
        booking.emergency_contact_name.as_deref().map(String::as_str),
        Some("Rosa Santos")
    );
    assert_eq!(
        booking.guest_request.as_deref().map(String::as_str),
        Some("We need a child seat")
    );
    assert_eq!(booking.total(), 550_000);

    let mut guests = booking.guests.iter().collect::<Vec<&Guest>>();
    guests.sort_by_key(|guest| guest.id);
    assert_eq!(guests.len(), 2);
    assert!(guests[0].is_lead);
    assert_eq!(guests[0].email.as_deref(), Some("maya@example.com"));
    assert_eq!(guests[0].birthday.as_deref(), Some(&BirthDate(date(1990, 5, 4))));
    assert_eq!(guests[1].rate_name.as_deref(), Some("Child"));
    assert_eq!(guests[1].name().as_deref(), Some("Santos"));
    assert_eq!(guests[1].held_until, Some("2027-01-02T01:00:00Z".parse()?));

    let sent = site.mail.sent::<GuestMail>();
    let html = sent[0].html().unwrap();
    assert_eq!(
        sent[0].subject(),
        format!("We received your booking {}", booking.reference)
    );
    assert!(sent[0].has_to("maya@example.com"));
    assert!(html.contains(&format!("/my-booking?reference={}", booking.reference)));
    // Anyone can type a stranger's address, so the email repeats no name that they typed...
    assert!(!html.contains("Maya") && !html.contains("Santos"));

    // The office hears about it, without the guests' personal details...
    let told = site.mail.queued::<StaffAlert>();
    let html = told[0].html().unwrap();
    assert!(told.len() == 1 && told[0].has_to("office@red-carabao.test"));
    assert!(html.contains(&format!("/bookings/{}", booking.id)));
    assert!(!html.contains("Santos") && !html.contains("example.com"));

    Ok(())
}

#[laravel::test]
async fn a_booking_can_be_seen_again_but_never_by_someone_else(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let booked = book(&app, &site.trip, json!({})).await;
    let reference = bookings().await?[0].reference.clone();

    for _ in 0..2 {
        app.get("/booked")
            .with_cookies_from(&booked)
            .await
            .assert_inertia()
            .component("public/Booked")
            .equals("reference", &reference)
            .equals("state", "held");
    }

    assert_eq!(bookings().await?.len(), 1);
    app.get("/booked").await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn booking_asks_about_news_only_with_the_box_ticked(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let alone = |name: &str, wants_news: bool| {
        let mut guest = lead();
        guest["first_name"] = json!(name);
        guest["email"] = json!(format!("{name}@example.com"));
        json!({ "guests": [guest], "total_centavos": 350_000, "wants_news": wants_news })
    };

    // Without news there is no box, so a tick in the request means nothing...
    book(&app, &site.trip, alone("Ana", true)).await.assert_redirect();
    update!(site.company { sends_news: true }).await?;
    book(&app, &site.trip, alone("Leo", false)).await.assert_redirect();
    assert_eq!(bookings().await?.len(), 2);
    site.mail.assert_queued_times::<ConfirmNews>(0);

    book(&app, &site.trip, alone("Noel", true)).await.assert_redirect();
    site.mail.assert_queued_times::<ConfirmNews>(1);
    site.mail.assert_queued_to::<ConfirmNews>("noel@example.com");

    Ok(())
}

#[laravel::test]
async fn a_mistake_says_which_field_to_fix(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let without = |field: &str| {
        let mut guest = lead();
        guest[field] = Value::Null;
        json!({ "guests": [guest], "total_centavos": 350_000 })
    };
    let mut young = lead();
    young["birthday"] = json!("2027-06-01");

    for (changes, field) in [
        (json!({ "accepts_terms": false }), "accepts_terms"),
        (json!({ "guests": [] }), "guests"),
        (json!({ "guests": vec![lead(); 11] }), "guests"),
        (
            json!({ "emergency_contact_number": "none" }),
            "emergency_contact_number",
        ),
        (without("last_name"), "guests.0.last_name"),
        (without("email"), "guests.0.email"),
        (without("contact_number"), "guests.0.contact_number"),
        (without("address"), "guests.0.address"),
        (without("nationality"), "guests.0.nationality"),
        (json!({ "guests": [young] }), "guests.0.birthday"),
        (
            json!({ "guests": vec![lead(); 5], "total_centavos": 1_750_000 }),
            "seats",
        ),
        (json!({ "total_centavos": 1 }), "status"),
        (json!({ "website": "https://spam.test" }), "status"),
    ] {
        book(&app, &site.trip, changes).await.assert_invalid(&[field]);
    }

    assert_eq!(bookings().await?.len(), 0);
    assert_eq!(Guest::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn nobody_accepts_terms_or_prices_that_changed_meanwhile(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let old = offer(&app, &site.trip).await;
    update!(site.company { booking_terms: "Bring a passport." }).await?;

    book(&app, &site.trip, json!({ "offer": old }))
        .await
        .assert_invalid(&["status"]);
    book(&app, &site.trip, json!({})).await.assert_redirect_to("/booked");

    let old = offer(&app, &site.trip).await;
    update!(site.package { base_price_centavos: 400_000 }).await?;
    book(&app, &site.trip, json!({ "offer": old }))
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_date_can_have_a_price_of_its_own(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    trip(&site.package, date(2027, 1, 20), 4).await?;
    let before = offer(&app, &site.trip).await;
    // 20% more than the package...
    update!(site.trip { own_price_centavos: 420_000 }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("tours.0.price_centavos", 350_000)
        .equals("tours.0.has_other_prices", true);
    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .equals("dates.0.price_centavos", 420_000)
        .equals("dates.0.rates.1.price_centavos", 240_000)
        .equals("dates.1.price_centavos", 350_000)
        .equals("tour.rates.0.price_centavos", 350_000);

    // Whoever read the old price has to see the new one first...
    book(&app, &site.trip, json!({ "offer": before }))
        .await
        .assert_invalid(&["status"]);
    book(&app, &site.trip, json!({ "total_centavos": 660_000 }))
        .await
        .assert_redirect();

    // ...and keeps what they booked for, whatever the date costs later.
    update!(site.trip { own_price_centavos: 500_000 }).await?;
    let [booking] = bookings().await?.try_into().unwrap();
    assert_eq!(booking.total(), 660_000);
    let prices: Vec<i64> = booking.rates.iter().map(|rate| rate.price_centavos).collect();
    assert_eq!(prices, [420_000, 240_000]);

    Ok(())
}

#[laravel::test]
async fn visitors_find_trips_by_place_kind_and_length(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    update!(site.package {
        place: "Bohol",
        kinds: vec!["Culture".to_owned(), "For families".into()],
    })
    .await?;
    let day = |title: &str| ItineraryDay {
        title: title.into(),
        description: None,
        ..ItineraryDay::default()
    };
    let dive = create!(TourPackage::factory().published() {
        title: "Apo Island Dive Safari",
        slug: "apo-dive",
        place: "Negros",
        kinds: vec!["Diving".to_owned()],
        itinerary: vec![day("Out"), day("Reefs"), day("Turtles"), day("Home")],
    })
    .await?;
    trip(&dive, date(2027, 1, 20), 4).await?;
    // Nobody can book this one, so nobody is told to look for it...
    create!(TourPackage::factory().published() { place: "Palawan", kinds: vec!["Trekking".to_owned()] }).await?;

    let everything = json!({
        "countries": [],
                "places": ["Bohol", "Negros"],
        "kinds": ["Culture", "Diving", "For families"],
        "lengths": ["day", "long"],
    });
    for (query, found) in [
        ("/", vec!["bohol-day-tour", "apo-dive"]),
        ("/?place=Negros", vec!["apo-dive"]),
        ("/?place=negros", vec!["apo-dive"]),
        ("/?kind=For+families", vec!["bohol-day-tour"]),
        ("/?length=long", vec!["apo-dive"]),
        ("/?place=Bohol&kind=Diving", vec![]),
        ("/?place=Palawan", vec![]),
        ("/?length=forever", vec!["bohol-day-tour", "apo-dive"]),
    ] {
        app.get(query)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("choices", everything.clone())
            .satisfies("tours", |tours: Vec<Value>| {
                let slugs: Vec<&str> = tours.iter().filter_map(|tour| tour["slug"].as_str()).collect();

                slugs == found
            });
    }
    // From this day on, only the dive is left...
    app.get("/?date=2027-01-15")
        .await
        .assert_inertia()
        .equals("choices.places", json!(["Negros"]));

    Ok(())
}

#[laravel::test]
async fn the_first_page_shows_each_kind_of_trip_with_a_photo(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let kinds = async || app.get("/").await.assert_ok().assert_inertia();
    update!(site.package { kinds: vec!["Culture".to_owned()] }).await?;
    // One kind is no choice...
    kinds().await.has_count("kinds", 0);

    let dive = create!(TourPackage::factory().published() {
        title: "Apo Island Dive Safari",
        slug: "apo-dive",
        kinds: vec!["Culture".to_owned(), "Diving".into(), "Whales".into()],
    })
    .await?;
    trip(&dive, date(2027, 1, 20), 4).await?;
    // Nobody can book this one...
    create!(TourPackage::factory().published() { kinds: vec!["Trekking".to_owned()] }).await?;

    for (position, name) in [(0, "main"), (1, "second"), (2, "third")] {
        create!(PackagePhoto::factory() { tour_package: &dive, position: position, name: name }).await?;
    }

    // The kind with the most trips comes first, and no photo shows twice while there are others.
    kinds()
        .await
        .has_count("kinds", 3)
        .equals("kinds.0.name", "Culture")
        .equals("kinds.0.trips", 2)
        .equals("kinds.0.photo.name", "third")
        .equals("kinds.1.name", "Diving")
        .equals("kinds.1.trips", 1)
        .equals("kinds.1.photo.name", "second")
        .equals("kinds.2.photo.name", "main");

    Ok(())
}

#[laravel::test]
async fn customers_book_only_when_the_company_is_ready(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let admin = User::factory().admin().create().await?;
    let soon = trip(&site.package, date(2027, 1, 2), 10).await?;

    // The cutoff is 24 hours before the trip leaves...
    book(&app, &soon, json!({})).await.assert_invalid(&["status"]);

    update!(site.company { takes_online_bookings: false }).await?;
    book(&app, &site.trip, json!({})).await.assert_invalid(&["status"]);
    app.get("/").await.assert_inertia().equals("can_book", false);

    // Customers accept the terms before they book, and the office hears about each booking by email...
    let open = async || {
        app.put("/settings/site/features")
            .json(json!({ "takes_online_bookings": true }))
            .acting_as(&admin)
            .await
    };
    let details = json!({ "name": "Red Carabao Tours", "contact_email": "office@red-carabao.test" });
    let terms = json!({
        "booking_terms": "Bring a valid ID.",
        "cancellation_policy": "Tell us early.",
        "cancellation_fees": [{ "days_before": 0, "percent": 100 }],
    });
    let save = async |path: &str, body: &Value| app.put(path).json(body.clone()).acting_as(&admin).await;
    let without = |body: &Value, field: &str| {
        let mut body = body.clone();
        body[field] = Value::Null;
        body
    };

    for (path, complete, field) in [
        ("/settings/company", &details, "contact_email"),
        ("/settings/terms", &terms, "booking_terms"),
        ("/settings/terms", &terms, "cancellation_policy"),
    ] {
        save("/settings/company", &details).await.assert_redirect();
        save("/settings/terms", &terms).await.assert_redirect();
        save(path, &without(complete, field)).await.assert_redirect();
        open().await.assert_invalid(&["takes_online_bookings"]);
    }

    save("/settings/terms", &terms).await.assert_redirect();
    open().await.assert_redirect_to("/settings/site/features");
    book(&app, &site.trip, json!({})).await.assert_redirect_to("/booked");

    // They stay while customers can book...
    save("/settings/company", &without(&details, "contact_email"))
        .await
        .assert_invalid(&["contact_email"]);
    for field in ["booking_terms", "cancellation_policy"] {
        save("/settings/terms", &without(&terms, field))
            .await
            .assert_invalid(&[field]);
    }

    Ok(())
}

#[laravel::test]
async fn one_person_or_program_cannot_hold_every_seat(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let large = trip(&site.package, date(2027, 1, 20), 1000).await?;

    for _ in 0..3 {
        book(&app, &large, json!({})).await.assert_redirect_to("/booked");
    }

    book(&app, &large, json!({})).await.assert_invalid(&["guests.0.email"]);

    // Another address from the same connection works until it holds 10 seats of this date...
    let mut other = lead();
    let mut alone = async |trip: &Departure, number: usize| {
        other["email"] = json!(format!("guest{number}@example.com"));
        book(&app, trip, json!({ "guests": [other], "total_centavos": 350_000 })).await
    };

    for number in 0..4 {
        alone(&large, number).await.assert_redirect_to("/booked");
    }

    alone(&large, 4).await.assert_invalid(&["status"]);

    // Another date works until the hourly limit...
    let another_day = trip(&site.package, date(2027, 1, 27), 1000).await?;
    alone(&another_day, 5).await.assert_redirect_to("/booked");
    alone(&another_day, 6).await.assert_invalid(&["status"]);
    assert_eq!(bookings().await?.len(), 8);

    Ok(())
}

#[laravel::test]
async fn an_affiliate_code_lowers_the_price_and_a_wrong_one_stops_nobody(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let code = create!(AffiliateCode::factory() {
        code: "MARIA10",
        discount: (Discount { kind: DiscountKind::Percent, amount: 10 }),
    })
    .await?;
    let mut paused = create!(AffiliateCode::factory() { code: "OLD" }).await?;
    update!(paused { is_active: false }).await?;

    for (text, is_known) in [("maria10", true), ("OLD", false), ("NOPE", false)] {
        app.get(format!("/book/{}?code={text}", site.trip.id))
            .await
            .assert_inertia()
            .equals("code.is_known", is_known);
    }

    book(
        &app,
        &site.trip,
        json!({ "affiliate_code": "maria10", "total_centavos": 495_000 }),
    )
    .await
    .assert_redirect_to("/booked");
    book(&app, &site.trip, json!({ "affiliate_code": "NOPE" }))
        .await
        .assert_redirect_to("/booked");

    let bookings = bookings().await?;
    assert_eq!(
        (bookings[0].affiliate_code_id, bookings[0].total()),
        (Some(code.id), 495_000)
    );
    assert_eq!((bookings[1].affiliate_code_id, bookings[1].total()), (None, 550_000));

    Ok(())
}

#[laravel::test]
async fn the_site_shows_only_its_own_company(app: Application) -> laravel::Result<()> {
    let site = site(&app).await?;
    let other = isla_verde("maya@example.com").await?;
    let mut package = other.package.clone();
    update!(package {
        status: PackageStatus::Published
    })
    .await?;
    let mut departure = other.departure.clone();
    update!(departure {
        departs_on: date(2027, 1, 20),
        decision_on: date(2027, 1, 20)
    })
    .await?;

    app.get("/").await.assert_ok().assert_dont_see("Isla Verde");
    app.get("/tours/same-address").await.assert_not_found();
    app.get(format!("/book/{}", other.departure.id))
        .await
        .assert_not_found();
    book(&app, &other.departure, json!({})).await.assert_not_found();

    let there = "http://isla-verde.tourkada.test";
    app.get(there).await.assert_see("Isla Verde Dive");
    app.get(format!("{there}/tours/bohol-day-tour"))
        .await
        .assert_not_found();

    // A booking stays at its company, even when a browser brings its session along...
    let booked = book(&app, &site.trip, json!({})).await;
    app.get(format!("{there}/booked"))
        .with_cookies_from(&booked)
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn the_teams_own_site_has_no_trips(app: Application) -> laravel::Result<()> {
    site(&app).await?;
    let team = "http://admin.tourkada.test";

    app.get(team).await.assert_redirect_to("/portal");

    for page in ["/tours/bohol-day-tour", "/booked"] {
        app.get(format!("{team}{page}")).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn nobody_books_before_booking_opens(app: Application) -> laravel::Result<()> {
    let mut site = site(&app).await?;
    let offer = offer(&app, &site.trip).await;
    // Ten days before the trip is today. With nine, booking opens tomorrow...
    update!(site.package { booking_opens_days: 9 }).await?;

    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .equals("dates.0.availability", "not_yet")
        .equals("dates.0.opens_on", "2027-01-02");
    app.get("/")
        .await
        .assert_inertia()
        .has_count("tours", 0)
        .equals("planned.0.opens_on", "2027-01-02");
    book(&app, &site.trip, json!({ "offer": offer }))
        .await
        .assert_invalid(&["status"]);
    app.post(format!("/waiting-list/{}", site.trip.id))
        .json(json!({ "email": "ana@example.com", "guests": 1 }))
        .await
        .assert_invalid(&["email"]);
    assert_eq!(bookings().await?.len(), 0);

    // The office can book at any time...
    let manager = User::factory().create().await?;
    app.post(format!("/departures/{}/bookings", site.trip.id))
        .acting_as(&manager)
        .json(json!({
            "seats": [{ "rate_name": null, "count": 1 }],
            "last_name": "Reyes",
            "contact_number": "+63 917 555 0101",
            "status": "confirmed",
            "source": "phone",
        }))
        .await
        .assert_valid(&[]);
    assert_eq!(bookings().await?.len(), 1);

    // It opens at midnight in the Philippines...
    app.travel_to("2027-01-01T15:59:00Z".parse::<Timestamp>()?);
    book(&app, &site.trip, json!({ "offer": offer }))
        .await
        .assert_invalid(&["status"]);
    app.travel_to("2027-01-01T16:00:00Z".parse::<Timestamp>()?);
    book(&app, &site.trip, json!({})).await.assert_valid(&[]);
    assert_eq!(bookings().await?.len(), 2);

    Ok(())
}
