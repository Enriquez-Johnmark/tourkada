use app::models::{
    Booking, BookingSource, Company, Departure, DepartureStatus, ExtraRate, Guest, PackageStatus, TourPackage, User,
};
use app::testing::{isla_verde, red_carabao};
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

const PAGE: &str = "/settings/import";

struct Office {
    admin: User,
    package: TourPackage,
    trip: Departure,
}

/// 1 January 2027, at 9 in the morning in the Philippines. The trip on 14 March is a draft with four seats.
async fn office(app: &Application) -> laravel::Result<Office> {
    red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    let package = create!(TourPackage::factory().published() {
        title: "Bohol Day Tour",
        slug: "bohol-day-tour",
        departure_time: "08:00",
        base_price_centavos: 250_000,
        extra_rates: vec![ExtraRate { name: "Child".into(), price_centavos: 150_000 }],
        max_pax: 4,
        min_pax: 1,
    })
    .await?;

    Ok(Office {
        admin: User::factory().admin().create().await?,
        trip: create!(Departure::factory() {
            tour_package: &package,
            departs_on: date(2027, 3, 14),
            decision_on: date(2027, 3, 7),
            departure_time: "08:00",
            min_pax: 1,
            capacity: 4,
        })
        .await?,
        package,
    })
}

async fn send(app: &Application, admin: &User, kind: &str, dates: &str, file: impl Into<Vec<u8>>) -> TestResponse {
    app.post(PAGE)
        .acting_as(admin)
        .attach("file", Attachment::from_data(file.into(), "file.csv"))
        .form([("kind", kind), ("dates", dates)])
        .await
}

#[laravel::test]
async fn a_company_brings_its_packages_departures_and_bookings(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let mail = mail::fake();

    // As Excel writes it, with its mark at the start and semicolons...
    send(
        &app,
        &office.admin,
        "packages",
        "year_first",
        "\u{feff}Title;Price;Summary;Departure time;Maximum guests\r\n\
         Siquijor & Apo Island;₱12,500.50;\"Two days; one night.\";1:30 PM;8\r\n;;;;\r\n",
    )
    .await
    .assert_valid(&[]);
    let siquijor = TourPackage::query()
        .order_by(TourPackage::id.desc())
        .first_or_fail()
        .await?;
    assert_eq!(
        (siquijor.title.as_str(), siquijor.slug.as_str(), siquijor.status),
        ("Siquijor & Apo Island", "siquijor-apo-island", PackageStatus::Draft)
    );
    assert_eq!(
        (
            siquijor.base_price_centavos,
            siquijor.departure_time.as_deref(),
            siquijor.min_pax,
            siquijor.max_pax
        ),
        (1_250_050, Some("13:30"), 1, 8)
    );
    assert_eq!(siquijor.summary.as_deref(), Some("Two days; one night."));

    send(
        &app,
        &office.admin,
        "departures",
        "month_first",
        "Package,Date,Seats,Price\nbohol day tour,04/03/2027,10,\nBohol Day Tour,2027-04-04,,3000\n",
    )
    .await
    .assert_valid(&[]);
    let april: Vec<_> = Departure::query()
        .filter(Departure::departs_on.ge(date(2027, 4, 1)))
        .order_by(Departure::departs_on.asc())
        .get()
        .await?
        .into_iter()
        .map(|trip| (trip.departs_on, trip.capacity, trip.own_price_centavos, trip.status))
        .collect();
    assert_eq!(
        april,
        [
            (date(2027, 4, 3), 10, None, DepartureStatus::Draft),
            (date(2027, 4, 4), 4, Some(300_000), DepartureStatus::Draft),
        ]
    );

    send(
        &app,
        &office.admin,
        "bookings",
        "day_first",
        "Booking,Package,Date,Last name,First name,Email,Birthday,Nationality,Price name,Price,Note\n\
         1042,Bohol Day Tour,14/03/2027,Santos,Maya,Maya@Example.com,31/05/1990,ph,,2000,Paid 1000 by bank\n\
         1042,,,Santos,,,,,Child,,\n",
    )
    .await
    .assert_valid(&[]);
    let booking = Booking::query().sole().await?;
    assert_eq!(
        (
            booking.source,
            booking.old_reference.as_deref(),
            booking.office_note.as_deref().map(String::as_str)
        ),
        (BookingSource::Imported, Some("1042"), Some("Paid 1000 by bank"))
    );
    let guests = Guest::query().order_by(Guest::id.asc()).get().await?;
    assert_eq!(
        guests.iter().map(|guest| guest.price_centavos).collect::<Vec<_>>(),
        [200_000, 150_000]
    );
    assert!(guests.iter().all(|guest| guest.confirmed_at.is_some()));
    assert_eq!(
        (guests[0].email.as_deref(), guests[0].nationality.as_deref()),
        (Some("maya@example.com"), Some("PH"))
    );
    assert_eq!(guests[0].birthday.as_deref().map(|day| day.0), Some(date(1990, 5, 31)));

    // It goes on sale with its booked seats taken, and the guests hear nothing about it.
    assert_eq!(
        Departure::find_or_fail(office.trip.id).await?.status,
        DepartureStatus::Scheduled
    );
    mail.assert_nothing_sent();
    app.get("/bookings?search=1042")
        .acting_as(&office.admin)
        .await
        .assert_inertia()
        .has_count("bookings.data", 1);

    Ok(())
}

#[laravel::test]
async fn a_mistake_is_shown_by_line_and_nothing_is_saved(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let before = (TourPackage::query().count().await?, Departure::query().count().await?);

    let answer = send(
        &app,
        &office.admin,
        "packages",
        "year_first",
        "Title,Price,Minimum guests,Maximum guests\nGood Trip,1000,,\nBohol Day Tour,1000,,\nOther,\"2.500,50\",,\n,100,,\n\
         Last,100,9,3\n",
    )
    .await;
    answer.assert_invalid(&["lines.3", "lines.4", "lines.5", "lines.6"]);
    answer.assert_valid(&["lines.2"]);

    send(
        &app,
        &office.admin,
        "departures",
        "day_first",
        "Package,Date\nBohol Day Tour,20/04/2027\nNobody's Tour,20/04/2027\nBohol Day Tour,04/20/2027\n\
         Bohol Day Tour,31/12/2026\nBohol Day Tour,14/03/2027\nBohol Day Tour,20/04/2027\n",
    )
    .await
    .assert_invalid(&["lines.3", "lines.4", "lines.5", "lines.6", "lines.7"]);

    send(
        &app,
        &office.admin,
        "bookings",
        "year_first",
        "Booking,Package,Date,Last name,Email,Phone,Nationality,Price name\n\
         1,Bohol Day Tour,2027-03-14,Santos,maya@example.com,,,\n\
         2,Bohol Day Tour,2027-03-15,Cruz,leo@example.com,,,\n\
         3,Bohol Day Tour,2027-03-14,Cruz,,,,\n\
         4,Bohol Day Tour,2027-03-14,,leo@example.com,,,\n\
         5,Bohol Day Tour,2027-03-14,Cruz,leo@example.com,6.39E+11,,\n\
         6,Bohol Day Tour,2027-03-14,Cruz,leo@example.com,,Filipino,Senior\n",
    )
    .await
    .assert_invalid(&["lines.3", "lines.4", "lines.5", "lines.6", "lines.7"]);

    for file in [
        "PK\u{3}\u{4}".as_bytes(),
        b"Title,Price\nPi\xf1as,100\n",
        b"Title\nTour\n",
        b"Title,Price,Colour\nTour,100,red\n",
        b"Title,Price\n",
    ] {
        send(&app, &office.admin, "packages", "year_first", file)
            .await
            .assert_invalid(&["file"]);
    }

    assert_eq!(
        (TourPackage::query().count().await?, Departure::query().count().await?),
        before
    );
    assert_eq!(Booking::query().count().await?, 0);
    assert_eq!(
        Departure::find_or_fail(office.trip.id).await?.status,
        DepartureStatus::Draft
    );

    Ok(())
}

#[laravel::test]
async fn a_seat_is_never_sold_twice(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let titles = "Booking,Package,Date,Last name,Email\n";
    let line = |number: u8, name: &str| format!("{number},Bohol Day Tour,2027-03-14,{name},{name}@example.com\n");

    // Four seats and five guests: the last one doesn't fit, so none is saved...
    let five: String = (1..=5).map(|number| line(number, &format!("Guest{number}"))).collect();
    send(&app, &office.admin, "bookings", "year_first", format!("{titles}{five}"))
        .await
        .assert_invalid(&["lines.6"]);
    assert_eq!(Booking::query().count().await?, 0);

    let three: String = (1..=3).map(|number| line(number, &format!("Guest{number}"))).collect();
    let file = format!("{titles}{three}");
    send(&app, &office.admin, "bookings", "year_first", file.clone())
        .await
        .assert_valid(&[]);

    // The same file again, by mistake...
    send(&app, &office.admin, "bookings", "year_first", file)
        .await
        .assert_invalid(&["lines.2", "lines.3", "lines.4"]);
    assert_eq!(Booking::query().count().await?, 3);

    // Two more guests than one seat, next to those who are here already...
    send(
        &app,
        &office.admin,
        "bookings",
        "year_first",
        format!("{titles}{}{}", line(6, "Guest6"), line(7, "Guest7")),
    )
    .await
    .assert_invalid(&["lines.3"]);
    assert_eq!(Guest::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn a_file_reaches_only_the_company_that_sends_it(app: Application) -> laravel::Result<()> {
    let office = office(&app).await?;
    let other = isla_verde("isla-verde@example.com").await?;
    let theirs = format!(
        "Booking,Package,Date,Last name,Email\n9,{},{},Santos,maya@example.com\n",
        other.package.title, other.departure.departs_on
    );

    send(&app, &office.admin, "bookings", "year_first", theirs)
        .await
        .assert_invalid(&["lines.2"]);
    let manager = User::factory().create().await?;
    app.get(PAGE).acting_as(&manager).await.assert_forbidden();
    let _: (Company, TourPackage) = (other.company, office.package);

    Ok(())
}
