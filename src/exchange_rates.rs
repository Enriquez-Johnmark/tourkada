//! What a peso is worth elsewhere, from the European Central Bank. It is a guide for guests: nothing is ever charged or
//! counted with it. The bank asks to be named as the source.

use std::collections::BTreeMap;

use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::philippine_time;

const SOURCE: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";
const KEY: &str = "exchange-rates";
/// The bank rests at weekends and over Easter. After that long, no guide is better than an old one.
const GOOD_FOR_DAYS: i64 = 7;
/// Where most guests come from.
const CURRENCIES: [&str; 17] = [
    "AUD", "CAD", "CHF", "CNY", "DKK", "EUR", "GBP", "HKD", "INR", "JPY", "KRW", "MYR", "NOK", "NZD", "SEK", "SGD",
    "USD",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    /// The day the bank set them.
    pub day: Date,
    /// How much of each currency is one peso.
    pub per_peso: BTreeMap<String, f64>,
}

impl Rates {
    /// Read the bank's list, which says what a euro is worth. A list we can't read counts as no list.
    fn read(list: &str) -> Option<Self> {
        let day = after(list, "time='")?.parse().ok()?;
        let mut per_euro: BTreeMap<&str, f64> = list
            .split("currency='")
            .skip(1)
            .filter_map(|line| {
                let rate: f64 = after(line, "rate='")?.parse().ok()?;
                let is_sound = rate.is_finite() && rate > 0.0;

                is_sound.then_some((line.get(..3)?, rate))
            })
            .collect();
        per_euro.insert("EUR", 1.0);
        let pesos = *per_euro.get("PHP")?;

        Some(Self {
            day,
            per_peso: CURRENCIES
                .into_iter()
                .filter_map(|currency| Some((currency.to_owned(), per_euro.get(currency)? / pesos)))
                .collect(),
        })
    }
}

fn after<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    text.split_once(start)?.1.split('\'').next()
}

pub async fn current() -> laravel::Result<Option<Rates>> {
    cache::get(KEY).await
}

/// Ask the bank for its newest rates. When it fails, the ones we have stay until they are too old.
pub async fn fetch() -> laravel::Result<()> {
    let list = client::get(SOURCE).timeout(20.seconds()).ensure_successful().await?;
    let rates =
        Rates::read(&list.text()).ok_or_else(|| laravel::Error::msg("the list of exchange rates can't be read"))?;
    let age = i64::from(philippine_time::today()?.since(rates.day)?.get_days());

    match (GOOD_FOR_DAYS - age).max(0) {
        0 => cache::forget(KEY).await.map(drop),
        days => cache::put(KEY, &rates, (days * 24).hours()).await,
    }
}
