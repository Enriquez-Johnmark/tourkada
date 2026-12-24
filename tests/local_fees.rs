//! W3.12: fees that guests pay to a government or a port.

use app::actions::costs;
use app::mail::GuestMail;
use app::models::{Booking, Departure, DepartureStatus, FeePaid, Guest, LocalFee, TourPackage, User};
use app::testing::red_carabao;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn fee(name: &str, pesos: i64, paid: FeePaid) -> LocalFee {
    LocalFee {
        name: name.to_owned(),
        price_centavos: pesos * 100,
        paid,
    }
}

async fn trip(app: &Application) -> laravel::Result<Departure> {
    let mut company = red_carabao().await?;
    app.travel_to("2027-01-01T01:00:00Z".parse::<Timestamp>()?);
    update!(company {
        takes_online_bookings: true
    })
    .await?;
    let package = create!(TourPackage::factory().published() {
        slug: "island-hopping",
        local_fees: vec![
            fee("Environmental fee", 200, FeePaid::InPrice),
            fee("Terminal fee", 30, FeePaid::OnTheDay),
        ],
    })
    .await?;

    create!(Departure::factory().status(DepartureStatus::Scheduled) {
        tour_package: package,
        departs_on: date(2027, 1, 11),
        decision_on: date(2027, 1, 11),
    })
    .await
}

#[laravel::test]
async fn guests_see_the_fees_before_they_book(app: Application) -> laravel::Result<()> {
    let trip = trip(&app).await?;
    let mail = mail::fake();
    let marco = User::factory().create().await?;

    app.get("/tours/island-hopping")
        .await
        .assert_inertia()
        .equals("tour.local_fees.0.name", "Environmental fee")
        .equals("tour.local_fees.1.paid", "on_the_day");
    app.get(format!("/book/{}", trip.id))
        .await
        .assert_inertia()
        .equals("local_fees.1.price_centavos", 3_000);

    let booking = create!(Booking::factory() { departure: &trip }).await?;
    create!(Guest::factory().confirmed().lead() { booking: &booking, email: "ana@example.com" }).await?;
    app.post(format!("/bookings/{}/confirmation-email", booking.id))
        .acting_as(&marco)
        .await
        .assert_redirect();
    mail.assert_sent_where::<GuestMail>(|sent| {
        let html = sent.html().unwrap_or_default();

        html.contains("Terminal fee, ₱30.00 each") && !html.contains("Environmental fee")
    });

    Ok(())
}

#[laravel::test]
async fn fees_in_the_price_are_not_what_the_company_earns(app: Application) -> laravel::Result<()> {
    let mut trip = trip(&app).await?;
    let marco = User::factory().create().await?;
    let booking = create!(Booking::factory() { departure: &trip }).await?;
    let guest = || Guest::factory().confirmed().for_(Guest::booking, &booking);
    create!(guest() { price_centavos: 250_000 }).await?;
    create!(guest() { price_centavos: 250_000 }).await?;
    // Nobody pays the port for someone who never came, or who only holds a seat...
    create!(guest() { price_centavos: 250_000, no_show_at: laravel::now(), no_show_override_reason: "Ill" }).await?;
    create!(Guest::factory() { booking: &booking, price_centavos: 250_000 }).await?;

    trip.load(Departure::tour_package).await?;
    let money = costs::money(std::slice::from_ref(&trip)).await?[&trip.id];
    assert_eq!(money.fees_centavos, 40_000);
    assert_eq!(money.profit_centavos, money.owed_centavos - 40_000);

    app.get("/reports?from=2027-01-01&to=2027-01-31")
        .acting_as(&marco)
        .await
        .assert_inertia()
        .equals("money.fees_centavos", 40_000);
    let file = app
        .get("/reports/export?from=2027-01-01&to=2027-01-31")
        .acting_as(&marco)
        .await;
    assert!(file.text().contains("\"400.00\",\"0.00\""), "{}", file.text());

    Ok(())
}
