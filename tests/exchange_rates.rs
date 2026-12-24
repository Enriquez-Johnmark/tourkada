//! W6.12: a guide price in the guest's own currency.

use app::exchange_rates::{self, Rates};
use app::jobs::FetchExchangeRates;
use app::testing::red_carabao;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

const BANK: &str = "www.ecb.europa.eu/*";

fn list(day: &str, pesos: &str) -> String {
    format!(
        "<Envelope><Cube><Cube time='{day}'><Cube currency='USD' rate='1.25'/><Cube currency='JPY' rate='175.00'/>\
         <Cube currency='TRY' rate='54.9'/><Cube currency='PHP' rate='{pesos}'/></Cube></Cube></Envelope>"
    )
}

async fn rates() -> laravel::Result<Rates> {
    Ok(exchange_rates::current().await?.expect("there are rates"))
}

#[laravel::test]
async fn guests_get_the_rates_of_the_bank(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    app.travel_to("2027-01-04T16:00:00Z".parse::<Timestamp>()?);

    // A new server has none yet, and the site works without them...
    let none = app.get("/exchange-rates").await;
    none.assert_ok();
    assert_eq!(none.text(), "null");

    let _http = client::fake().with(BANK, list("2027-01-04", "50.00").as_str());
    app.job(FetchExchangeRates).await.assert_succeeded();
    let answer = app.get("/exchange-rates").await;
    answer.assert_ok().assert_json(json!({
        "day": "2027-01-04",
        "per_peso": { "USD": 0.025, "JPY": 3.5, "EUR": 0.02 },
    }));
    // Only what the site offers...
    assert!(!answer.text().contains("TRY"));

    Ok(())
}

#[laravel::test]
async fn a_failure_keeps_the_rates_until_they_are_too_old(app: Application) -> laravel::Result<()> {
    app.travel_to("2027-01-04T16:00:00Z".parse::<Timestamp>()?);
    let sound = list("2027-01-04", "50.00");
    {
        let _http = client::fake().with(BANK, sound.as_str());
        app.job(FetchExchangeRates).await.assert_succeeded();
    }

    for nonsense in [
        "<html>Back soon</html>",
        &list("2027-01-05", "0"),
        &list("2027-01-05", "NaN"),
        &list("soon", "50"),
    ] {
        let _http = client::fake().with(BANK, nonsense);
        assert!(exchange_rates::fetch().await.is_err(), "{nonsense}");
        assert_eq!(rates().await?.per_peso["USD"], 0.025);
    }

    let _http = client::fake().with(BANK, client::response().status(503));
    assert!(exchange_rates::fetch().await.is_err());
    app.travel_to("2027-01-10T15:00:00Z".parse::<Timestamp>()?);
    assert_eq!(rates().await?.day.to_string(), "2027-01-04");
    app.travel_to("2027-01-12T16:00:00Z".parse::<Timestamp>()?);
    assert_eq!(exchange_rates::current().await?, None);

    // The bank's own list can be old too...
    let _http = client::fake().with(BANK, sound.as_str());
    exchange_rates::fetch().await?;
    assert_eq!(exchange_rates::current().await?, None);

    Ok(())
}
