use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{
    Booking, Guest, PortalPolicy, Rate, TourPackage, TripReport, User, Vehicle, boat_rates, rates_of, van_rates,
};
use crate::{philippine_time, time_zones};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DepartureStatus {
    Draft,
    /// On sale, but the company hasn't promised that it will run.
    Scheduled,
    /// The company has decided that it will run.
    Confirmed,
    Completed,
    Cancelled,
    /// Its bookings went to another departure.
    Moved,
}

impl DepartureStatus {
    /// The only changes BR-6a allows.
    pub fn can_become(self, next: Self) -> bool {
        use DepartureStatus::*;

        matches!(
            (self, next),
            (Draft, Scheduled)
                | (Scheduled, Confirmed | Cancelled | Moved)
                | (Confirmed, Completed | Cancelled | Moved)
        )
    }

    /// Nothing about the departure can change any more.
    pub fn is_final(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Moved)
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Draft => "a draft",
            Self::Scheduled => "scheduled",
            Self::Confirmed => "confirmed",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Moved => "moved",
        }
    }
}

/// Whether a cost is one amount for the trip, such as the boat, or one for each guest, such as lunch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CostPer {
    Trip,
    Guest,
}

/// What the company pays to run a departure.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Cost {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, min_value(0), max_value(100_000_000), label = "amount")]
    pub centavos: i64,
    #[validate(required)]
    pub per: CostPer,
}

/// One package on one date. Two departures never share seats, even on the same date.
#[model]
pub struct Departure {
    pub id: u64,
    pub tour_package_id: u64,
    /// The schedule that created it, if one did.
    pub departure_schedule_id: Option<u64>,
    #[default]
    pub status: DepartureStatus,
    /// The date and the time on the clock of the trip.
    pub departs_on: Date,
    pub departure_time: String,
    /// The package's. The database keeps it the same.
    #[default]
    pub time_zone: String,
    pub min_pax: i32,
    pub capacity: i32,
    /// The standard price on this date, when it isn't the package's.
    pub own_price_centavos: Option<i64>,
    /// The last day to decide whether a departure below its minimum runs.
    pub decision_on: Date,
    pub cancellation_reason: Option<String>,
    /// Its guests are being asked to move, so nobody else can book it.
    #[default]
    pub is_moving: bool,
    /// For one group, who book it with a link. Nobody else learns that it exists.
    #[default]
    pub is_private: bool,
    /// What the link has. Pages that show the link add it themselves.
    #[serde(skip)]
    pub private_code: Option<String>,
    /// The boat or van that its group has to itself. Such a trip is private, and its own price is the price of the whole
    /// vehicle.
    pub boat_id: Option<u64>,
    /// How many guests the price of the boat covers, and what each one after them pays.
    pub included_guests: Option<i32>,
    pub extra_guest_centavos: Option<i64>,
    /// From when until when a ride needs its van, with the empty drives. Any other trip needs its vehicles for whole days.
    pub busy_from: Option<Timestamp>,
    pub busy_until: Option<Timestamp>,
    /// Where its guests talk to each other, such as a WhatsApp group. Only confirmed guests get it.
    #[serde(skip)]
    pub group_chat_url: Option<String>,
    /// When the Managers were told that it is below its minimum.
    #[serde(skip)]
    pub decision_alerted_at: Option<Timestamp>,
    /// Only for the office, so a page that shows them asks for them by name.
    #[default]
    #[serde(skip)]
    pub costs: Json<Vec<Cost>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
    #[belongs_to]
    pub boat: BelongsTo<Option<Vehicle>>,
    #[has_many]
    pub bookings: HasMany<Booking>,
    #[has_many]
    pub trip_reports: HasMany<TripReport>,
    /// The people who run it.
    #[belongs_to_many]
    pub staff: BelongsToMany<User>,
    /// What carries its guests.
    #[belongs_to_many]
    pub vehicles: BelongsToMany<Vehicle>,
}

/// An itinerary has at most this many days, so a trip that left earlier has ended.
pub const LONGEST_TRIP_DAYS: i64 = 30;

impl Departure {
    /// It was put on sale, wasn't called off and hasn't left.
    pub fn is_upcoming(&self) -> laravel::Result<bool> {
        let will_run = matches!(self.status, DepartureStatus::Scheduled | DepartureStatus::Confirmed);

        Ok(will_run && !self.has_left()?)
    }

    /// A drive that one group booked for itself.
    pub fn is_ride(&self) -> bool {
        self.busy_from.is_some()
    }

    /// From when until when nothing else can have its vehicles. Needs the package.
    pub fn busy(&self) -> laravel::Result<(Timestamp, Timestamp)> {
        if let (Some(from), Some(until)) = (self.busy_from, self.busy_until) {
            return Ok((from, until));
        }

        Ok((
            self.moment(self.departs_on, "00:00")?,
            self.moment(self.last_day() + 1.day(), "00:00")?,
        ))
    }

    /// The first and the last day on which its vehicles are busy. Needs the package.
    pub fn busy_days(&self) -> laravel::Result<(Date, Date)> {
        let (from, until) = self.busy()?;

        Ok((
            from.in_tz(&self.time_zone)?.date(),
            (until - 1.second()).in_tz(&self.time_zone)?.date(),
        ))
    }

    /// What one guest pays here, with the standard price first. A price of the date's own changes the package's other
    /// prices by as much, in whole pesos (BR-11a). Needs the package.
    pub fn rates(&self) -> Vec<Rate> {
        if let (Some(_), Some(price), Some(extra)) = (self.boat_id, self.own_price_centavos, self.extra_guest_centavos)
        {
            if self.is_ride() {
                return van_rates(price);
            }

            return boat_rates(price, extra);
        }

        let mut rates = rates_of(&self.tour_package);
        let standard = self.tour_package.base_price_centavos;

        if let Some(own) = self.own_price_centavos {
            for rate in &mut rates {
                rate.price_centavos = match rate.name {
                    Some(_) if standard > 0 => (rate.price_centavos * own + standard * 50) / (standard * 100) * 100,
                    Some(_) => rate.price_centavos,
                    None => own,
                };
            }
        }

        rates
    }

    /// The price of a group's next guest on its boat, when this many are coming already.
    pub fn boat_rate(&self, coming: usize) -> Option<Rate> {
        let included = usize::try_from(self.included_guests.filter(|_| self.boat_id.is_some())?).ok()?;
        let place = match coming {
            0 => 0,
            coming if coming < included => 1,
            _ => 2,
        };

        self.rates().into_iter().nth(place)
    }

    /// Whether someone with this code, or without one, may see it on the booking site. Guests book a whole boat on the
    /// boat's own page, never here.
    pub fn opens_with(&self, code: Option<&str>) -> bool {
        if self.boat_id.is_some() {
            return false;
        }

        !self.is_private || (code.is_some() && code == self.private_code.as_deref())
    }

    /// What a reminder is about. A group on a boat moves to another day with its departure, and is reminded again.
    pub fn key_for_emails(&self) -> String {
        match self.boat_id {
            Some(_) => format!("{}:{}", self.id, self.departs_on),
            None => self.id.to_string(),
        }
    }

    /// Needs the package.
    pub fn price_centavos(&self) -> i64 {
        self.own_price_centavos.unwrap_or(self.tour_package.base_price_centavos)
    }

    pub fn takes_bookings(&self) -> laravel::Result<bool> {
        Ok(!self.is_moving && self.is_upcoming()?)
    }

    /// The day has come to decide whether it runs, and too few guests are confirmed (BR-6).
    pub fn needs_decision(&self, confirmed: i64) -> laravel::Result<bool> {
        // The group of a boat booked it for itself, however few they are...
        Ok(self.status == DepartureStatus::Scheduled
            && self.boat_id.is_none()
            && self.takes_bookings()?
            && philippine_time::today()? >= self.decision_on
            && confirmed < i64::from(self.min_pax))
    }

    /// Guests arrive on the day of the trip, and marks stay open until someone completes the departure.
    pub fn takes_check_ins(&self) -> laravel::Result<bool> {
        let will_run = matches!(self.status, DepartureStatus::Scheduled | DepartureStatus::Confirmed);

        Ok(will_run && self.today()? >= self.departs_on)
    }

    /// Whether the day of the trip has come, and it wasn't called off.
    pub fn has_started(&self) -> laravel::Result<bool> {
        let has_run = matches!(
            self.status,
            DepartureStatus::Scheduled | DepartureStatus::Confirmed | DepartureStatus::Completed
        );

        Ok(has_run && self.today()? >= self.departs_on)
    }

    /// Until when a phone may keep the list of guests, for places without a signal. It starts the day before the trip.
    /// Needs the package.
    pub fn kept_until(&self) -> laravel::Result<Option<Timestamp>> {
        let will_run = matches!(self.status, DepartureStatus::Scheduled | DepartureStatus::Confirmed);
        let today = self.today()?;

        if !will_run || today < self.departs_on - 1.day() || today > self.last_day() {
            return Ok(None);
        }

        self.moment(self.last_day() + 1.day(), "00:00").map(Some)
    }

    /// The last moment guests can book. Needs the package.
    pub fn booking_cutoff(&self) -> laravel::Result<Timestamp> {
        let leaves = self.leaves_at()?;

        Ok(leaves - i64::from(self.tour_package.booking_cutoff_hours).hours())
    }

    /// The day from which guests can book, while it hasn't come. A private date is for a group that talked to the office
    /// already, so it never waits. Needs the package.
    pub fn opens_on(&self) -> laravel::Result<Option<Date>> {
        if self.is_private && self.boat_id.is_none() {
            return Ok(None);
        }

        self.tour_package.opens_on(self.departs_on)
    }

    /// The day the trip ends, one day for each day of its itinerary. Needs the package.
    pub fn last_day(&self) -> Date {
        self.tour_package.last_day_from(self.departs_on)
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.departs_on <= other.last_day() && other.departs_on <= self.last_day()
    }

    /// The moment that a clock there shows this day and time.
    pub fn moment(&self, day: Date, time: &str) -> laravel::Result<Timestamp> {
        time_zones::moment(&self.time_zone, day, time)
    }

    pub fn leaves_at(&self) -> laravel::Result<Timestamp> {
        self.moment(self.departs_on, &self.departure_time)
    }

    /// The date there.
    pub fn today(&self) -> laravel::Result<Date> {
        time_zones::today(&self.time_zone)
    }

    pub fn has_left(&self) -> laravel::Result<bool> {
        Ok(self.leaves_at()? <= laravel::now().timestamp())
    }
}

/// Who may see and mark the guests of a departure at the meeting point.
pub struct CheckInPolicy;

#[policy]
impl CheckInPolicy {
    /// Field staff see guests' phone numbers only on the trips they run, and only until the trip is completed.
    pub async fn open(user: &User, departure: &Departure) -> laravel::Result<bool> {
        if PortalPolicy::manage_packages(user) {
            return Ok(true);
        }

        let will_run = matches!(
            departure.status,
            DepartureStatus::Scheduled | DepartureStatus::Confirmed
        );

        Ok(will_run && user.is_active() && departure.staff().query().filter(User::id.eq(user.id)).exists().await?)
    }

    /// The list for the port has everyone's address, so field staff see it only once the trip is near.
    pub async fn list_passengers(user: &User, departure: &Departure) -> laravel::Result<bool> {
        if PortalPolicy::manage_packages(user) {
            return Ok(true);
        }

        let is_near = departure.departs_on <= departure.today()? + 1.day();

        Ok(is_near && Self::open(user, departure).await?)
    }

    pub async fn mark(user: &User, guest: &Guest) -> laravel::Result<bool> {
        Self::runs_trip_of(user, guest.booking_id).await
    }

    /// Take the rest of the money at the meeting point.
    pub async fn collect(user: &User, booking: &Booking) -> laravel::Result<bool> {
        Self::runs_trip_of(user, booking.id).await
    }

    async fn runs_trip_of(user: &User, booking_id: u64) -> laravel::Result<bool> {
        let departure = Departure::query()
            .has_where(Departure::bookings, Booking::id.eq(booking_id))
            .first_or_fail()
            .await?;

        Self::open(user, &departure).await
    }
}

#[factory(Departure)]
pub struct DepartureFactory;

impl DepartureFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Departure> {
        let departs_on = laravel::now().date() + 30.days();

        create!(Departure {
            tour_package: TourPackage::factory().published(),
            departs_on: departs_on,
            departure_time: "08:00",
            min_pax: 4,
            capacity: 12,
            decision_on: departs_on - 7.days(),
        })
    }

    pub fn status(self, status: DepartureStatus) -> Self {
        self.state(move |departure, _| {
            let departure = departure.status(status);

            if status == DepartureStatus::Cancelled {
                departure.cancellation_reason("Typhoon")
            } else {
                departure
            }
        })
    }
}
