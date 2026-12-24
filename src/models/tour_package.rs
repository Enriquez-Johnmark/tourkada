use laravel::db::{Builder, Json};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{FeeStep, ride_fees};
use crate::philippine_time;
use crate::videos::{self, Player};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PackageStatus {
    Draft,
    Published,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DownpaymentType {
    Percent,
    Fixed,
    Full,
}

#[laravel::input]
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ItineraryDay {
    #[validate(required, max_length(150))]
    pub title: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    /// Where the day goes, in order. The trip's page draws a map of them.
    #[serde(default)]
    #[validate(max_items(10))]
    pub stops: Vec<Stop>,
    /// Those that the price includes.
    #[serde(default)]
    #[validate(max_items(3), distinct)]
    pub meals: Vec<Meal>,
    /// Where guests sleep that night.
    #[serde(default)]
    #[validate(max_length(100), label = "where guests sleep")]
    pub stay: Option<String>,
}

/// A place on the map. The package form refuses one outside the Philippines for a trip at home.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stop {
    #[validate(required, max_length(80))]
    pub name: String,
    #[validate(
        required.message("Choose a place from the list, or paste its position from Google Maps."),
        between(-90.0, 90.0).message("There is no such position.")
    )]
    pub latitude: f64,
    #[validate(
        required.message("Choose a place from the list, or paste its position from Google Maps."),
        between(-180.0, 180.0).message("There is no such position.")
    )]
    pub longitude: f64,
}

impl Stop {
    /// What of the position is outside the map of the Philippines, which has some sea around it.
    pub fn outside_philippines(&self) -> impl Iterator<Item = &'static str> {
        [
            ("latitude", (4.2..=21.4).contains(&self.latitude)),
            ("longitude", (116.0..=127.2).contains(&self.longitude)),
        ]
        .into_iter()
        .filter_map(|(field, is_inside)| (!is_inside).then_some(field))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Meal {
    Breakfast,
    Lunch,
    Dinner,
}

/// How much of their body a trip asks of guests, from least to most. `lib/activity.ts` says what each means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ActivityLevel {
    Easy,
    Light,
    Moderate,
    Active,
    Hard,
}

/// A video on YouTube or Vimeo. `videos.rs` reads its address.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VideoLink {
    #[validate(required, max_length(80), label = "title")]
    pub title: String,
    #[validate(required, max_length(300), label = "link")]
    pub url: String,
}

/// A price other than the standard one, such as child or senior.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExtraRate {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, min_value(0), max_value(100_000_000), label = "price")]
    pub price_centavos: i64,
}

/// Whether an extra is for one guest, such as a kayak, or for everyone on the booking, such as a private boat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExtraPer {
    Guest,
    Booking,
}

/// Something to add to a booking for a price.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Extra {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, min_value(0), max_value(100_000_000), label = "price")]
    pub price_centavos: i64,
    #[validate(required)]
    pub per: ExtraPer,
}

/// When guests pay a fee that isn't for the company.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FeePaid {
    /// The company passes it on.
    InPrice,
    /// The guest pays it there, so it is never part of what they owe the company.
    OnTheDay,
}

/// What each guest pays to a government or a port, such as an environmental fee.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LocalFee {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, min_value(1), max_value(100_000_000), label = "amount")]
    pub price_centavos: i64,
    #[validate(required)]
    pub paid: FeePaid,
}

/// Where the van stops for guests. It keeps minutes instead of a time, because a date can leave at a time of its own.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PickupPlace {
    #[validate(required, max_length(100))]
    pub name: String,
    /// How long before the trip leaves.
    #[validate(required, between(0, 720), label = "minutes")]
    pub minutes_before: i32,
}

/// Every price is a whole number of centavos, so no amount is ever rounded.
#[model]
pub struct TourPackage {
    pub id: u64,
    pub title: String,
    pub slug: String,
    #[default]
    pub status: PackageStatus,
    pub summary: Option<String>,
    /// Where the trip goes, such as Bohol. Guests search by it.
    pub place: Option<String>,
    /// A drive that one group books for itself. `rides` has the rest of it, and no list of trips shows it.
    #[default]
    #[serde(skip)]
    pub is_ride: bool,
    /// Two letters, such as PH.
    #[default]
    pub country: String,
    /// Whose clock its departures follow. The database gives them the same.
    #[default]
    pub time_zone: String,
    /// What sort of trip it is, such as Diving or For families.
    #[default]
    pub kinds: Json<Vec<String>>,
    pub activity_level: Option<ActivityLevel>,
    /// The best moments of the trip, a short line each.
    #[default]
    pub highlights: Json<Vec<String>>,
    /// Who enjoys the trip, a short line each.
    #[default]
    pub good_for: Json<Vec<String>>,
    /// Who should choose another trip, a short line each.
    #[default]
    pub not_for: Json<Vec<String>>,
    #[default]
    pub videos: Json<Vec<VideoLink>>,
    pub itinerary: Json<Vec<ItineraryDay>>,
    pub inclusions: Json<Vec<String>>,
    pub exclusions: Json<Vec<String>>,
    /// Every guest signs the company's waiver before the trip.
    #[default]
    pub needs_waiver: bool,
    pub check_in_info: Option<String>,
    pub briefing_info: Option<String>,
    pub meeting_point: Option<String>,
    #[default]
    pub pickup_places: Json<Vec<PickupPlace>>,
    pub departure_time: Option<String>,
    pub arrival_time: Option<String>,
    /// What guests read when they are back, such as where everyone meets tonight. No email without it.
    pub after_trip_message: Option<String>,
    pub base_price_centavos: i64,
    pub extra_rates: Json<Vec<ExtraRate>>,
    #[default]
    pub extras: Json<Vec<Extra>>,
    #[default]
    pub local_fees: Json<Vec<LocalFee>>,
    pub downpayment_type: DownpaymentType,
    pub downpayment_percent: Option<i32>,
    pub downpayment_centavos: Option<i64>,
    pub non_refundable_centavos: i64,
    /// Used instead of the company's own fees.
    pub cancellation_fees: Option<Json<Vec<FeeStep>>>,
    pub min_pax: i32,
    pub max_pax: i32,
    pub booking_cutoff_hours: i32,
    /// How many days before a date guests can start to book it. Empty means as soon as it is on sale.
    pub booking_opens_days: Option<i32>,
    /// When it will run, in the company's own words, while it has no date yet.
    pub expected_when: Option<String>,
    pub decision_days: i32,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TourPackage {
    /// Every package that is a trip. Start here, not with `query`, wherever a ride has no place.
    pub fn trips() -> Builder<Self> {
        Self::query().filter(Self::is_ride.eq(false))
    }

    /// What the price of one guest has in it for someone else.
    pub fn fees_in_price(&self) -> i64 {
        self.fees_paid(FeePaid::InPrice).map(|fee| fee.price_centavos).sum()
    }

    /// The day a trip that leaves on this day ends, one day for each day of its itinerary.
    pub fn last_day_from(&self, day: Date) -> Date {
        let days = i64::try_from(self.itinerary.len()).unwrap_or(1).max(1);

        day + (days - 1).days()
    }

    /// The day from which guests can book this day, while it hasn't come.
    pub fn opens_on(&self, day: Date) -> laravel::Result<Option<Date>> {
        let Some(days) = self.booking_opens_days else {
            return Ok(None);
        };
        let opens_on = day - i64::from(days).days();

        Ok((opens_on > philippine_time::today()?).then_some(opens_on))
    }

    pub fn players(&self) -> Vec<Player> {
        videos::players(&self.videos)
    }

    pub fn fees_paid(&self, paid: FeePaid) -> impl Iterator<Item = &LocalFee> {
        self.local_fees.iter().filter(move |fee| fee.paid == paid)
    }

    /// Whether guests who already booked would notice the difference on the day.
    pub fn changes_trip_of(&self, before: &Self) -> bool {
        !same_days(&self.itinerary, &before.itinerary)
            || self.time_zone != before.time_zone
            || self.inclusions != before.inclusions
            || self.exclusions != before.exclusions
            || self.meeting_point != before.meeting_point
            || self.pickup_places != before.pickup_places
            || self.check_in_info != before.check_in_info
    }

    /// What a customer would find missing if this package went live now.
    pub fn missing_for_publication(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();

        if self.summary.is_none() {
            missing.push("a summary");
        }

        if self.itinerary.is_empty() {
            missing.push("at least one itinerary day");
        }

        if self.meeting_point.is_none() {
            missing.push("a meeting point");
        }

        if self.departure_time.is_none() {
            missing.push("a departure time");
        }

        if self.base_price_centavos == 0 {
            missing.push("a price above zero");
        }

        missing
    }
}

/// A stop that only moved on the map is still the same trip.
fn same_days(one: &[ItineraryDay], other: &[ItineraryDay]) -> bool {
    let names = |day: &ItineraryDay| -> Vec<String> { day.stops.iter().map(|stop| stop.name.clone()).collect() };

    one.len() == other.len()
        && one.iter().zip(other).all(|(one, other)| {
            names(one) == names(other)
                && ItineraryDay {
                    stops: Vec::new(),
                    ..one.clone()
                } == ItineraryDay {
                    stops: Vec::new(),
                    ..other.clone()
                }
        })
}

#[factory(TourPackage)]
pub struct TourPackageFactory;

impl TourPackageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TourPackage> {
        create!(TourPackage {
            title: "Bohol Countryside Tour",
            slug: format!("bohol-{}", laravel::str::random(8).to_lowercase()),
            summary: fake.sentence(),
            itinerary: vec![ItineraryDay {
                title: "Arrival".into(),
                description: Some("Pick-up at the pier.".into()),
                ..ItineraryDay::default()
            }],
            inclusions: vec!["Lunch".to_owned()],
            exclusions: Vec::<String>::new(),
            meeting_point: "Tagbilaran Pier",
            departure_time: "08:00",
            base_price_centavos: 350_000,
            extra_rates: Vec::<ExtraRate>::new(),
            downpayment_type: DownpaymentType::Percent,
            downpayment_percent: 30,
            non_refundable_centavos: 0,
            min_pax: 4,
            max_pax: 12,
            booking_cutoff_hours: 24,
            decision_days: 7,
        })
    }

    pub fn published(self) -> Self {
        self.state(|package, _| package.status(PackageStatus::Published).published_at(laravel::now()))
    }

    /// The part of a ride that is sold. It still needs its `Ride`.
    pub fn ride(self) -> Self {
        self.published().state(|package, faker| {
            package
                .title("Puerto Princesa Airport to El Nido")
                .slug(format!("airport-to-el-nido-{}", faker.unique().number(1..=99_999)))
                .is_ride(true)
                .itinerary(Vec::<ItineraryDay>::new())
                .meeting_point("Puerto Princesa Airport")
                .departure_time(None::<String>)
                .base_price_centavos(600_000)
                .cancellation_fees(ride_fees(1))
                .min_pax(1)
                .max_pax(1000)
                .decision_days(0)
        })
    }
}
