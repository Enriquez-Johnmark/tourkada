//! Reads a new company's packages, departures and bookings in from spreadsheets. A file is saved whole or not at all, by
//! the same rules as everything typed on a page.

use std::collections::{BTreeMap, HashMap};

use laravel::db;
use laravel::model::{Fill, create, update};
use laravel::prelude::*;
use laravel::str::Str;
use laravel::time::ToSpan;
use laravel::time::civil::{Date, Time};
use laravel::validation::{InvalidInput, Validate, ValidationError, invalid};
use serde::{Deserialize, Serialize};

use crate::actions::bookings::{self, NewBooking, Seats, find_rate};
use crate::actions::{audit, departures};
use crate::models::{
    AuditAction, BirthDate, Booking, BookingSource, Departure, DepartureStatus, DownpaymentType, Guest, PackageStatus,
    TourPackage, User,
};
use crate::philippine_time;
use crate::rules::{Birthday, COUNTRIES, PhoneNumber};

/// A file with more takes too long to save in one go, and keeps other people waiting for the same seats.
pub const MOST_LINES: usize = 500;
/// More than anyone would fix before trying again.
const MOST_MISTAKES: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Packages,
    Departures,
    Bookings,
}

/// How the file writes 31 January 2027. Asked and never guessed, because 3/4 can be two different days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DateOrder {
    YearFirst,
    DayFirst,
    MonthFirst,
}

/// A column of a file, as the page explains it.
#[derive(Serialize)]
pub struct Column {
    pub name: &'static str,
    pub is_required: bool,
    pub about: &'static str,
    pub example: &'static str,
}

const fn column(name: &'static str, is_required: bool, about: &'static str, example: &'static str) -> Column {
    Column {
        name,
        is_required,
        about,
        example,
    }
}

const PACKAGES: &[Column] = &[
    column("Title", true, "The name guests see.", "Bohol Countryside Day Tour"),
    column("Price", true, "For one guest, in pesos.", "2500"),
    column(
        "Summary",
        false,
        "One or two sentences.",
        "Chocolate Hills, tarsiers and a river lunch.",
    ),
    column("Place", false, "Where the trip goes.", "Bohol"),
    column("Meeting point", false, "Where guests come to.", "Tagbilaran Pier"),
    column("Departure time", false, "Such as 08:00.", "08:00"),
    column("Minimum guests", false, "1 when it's empty.", "4"),
    column("Maximum guests", false, "12 when it's empty.", "12"),
];

const DEPARTURES: &[Column] = &[
    column(
        "Package",
        true,
        "Its title, as it is here.",
        "Bohol Countryside Day Tour",
    ),
    column("Date", true, "The day it leaves.", "2027-03-14"),
    column("Time", false, "The package's own when it's empty.", "08:00"),
    column("Seats", false, "The package's own when it's empty.", "12"),
    column("Minimum guests", false, "The package's own when it's empty.", "4"),
    column("Price", false, "Only when this date has another price.", ""),
];

const BOOKINGS: &[Column] = &[
    column(
        "Booking",
        true,
        "Your own number for it. Lines with the same number are one booking.",
        "1042",
    ),
    column(
        "Package",
        true,
        "Its title, as it is here.",
        "Bohol Countryside Day Tour",
    ),
    column("Date", true, "The day it leaves.", "2027-03-14"),
    column("Time", false, "Only when the package leaves twice that day.", ""),
    column(
        "Last name",
        true,
        "Of the guest. Needed on the first line of a booking.",
        "Santos",
    ),
    column("First name", false, "", "Maya"),
    column(
        "Email",
        false,
        "The first guest needs this or a phone number.",
        "maya@example.com",
    ),
    column("Phone", false, "With the country code.", "+63 917 555 0101"),
    column("Nationality", false, "Two letters, such as PH or US.", "PH"),
    column("Birthday", false, "Written like the other dates.", "1990-05-31"),
    column(
        "Price name",
        false,
        "Such as Child. The standard price when it's empty.",
        "",
    ),
    column(
        "Price",
        false,
        "What this guest pays, when you agreed on another price.",
        "",
    ),
    column("Note", false, "Only your office reads it.", "Paid 1,000 by bank"),
];

impl Kind {
    pub fn columns(self) -> &'static [Column] {
        match self {
            Self::Packages => PACKAGES,
            Self::Departures => DEPARTURES,
            Self::Bookings => BOOKINGS,
        }
    }
}

/// Save everything in the file, and return how many records that made.
pub async fn run(actor: &User, kind: Kind, dates: DateOrder, file: &[u8]) -> laravel::Result<usize> {
    let lines = read(kind, file)?;

    // Boxed here and below, because large transactions inside each other can overflow the stack...

    db::transaction(async |_| {
        let mut mistakes = Mistakes::default();
        let count = match kind {
            Kind::Packages => Box::pin(packages(actor, &lines, &mut mistakes)).await?,
            Kind::Departures => Box::pin(add_departures(actor, dates, &lines, &mut mistakes)).await?,
            Kind::Bookings => Box::pin(add_bookings(actor, dates, &lines, &mut mistakes)).await?,
        };
        // The error takes back what the other lines saved...
        mistakes.refuse()?;

        Ok(count)
    })
    .await
}

/// What is wrong, by the number that the spreadsheet shows next to the line.
#[derive(Default)]
struct Mistakes(BTreeMap<usize, Vec<String>>);

impl Mistakes {
    fn add(&mut self, line: usize, message: impl Into<String>) {
        self.0.entry(line).or_default().push(message.into());
    }

    /// Keep the reason when it is about the data, and stop when something broke.
    fn add_error(&mut self, line: usize, error: laravel::Error) -> laravel::Result<()> {
        let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
            return Err(error);
        };

        for message in invalid.errors().iter().flat_map(|(_, messages)| messages) {
            self.add(line, message.to_string());
        }

        Ok(())
    }

    async fn check(&mut self, line: usize, values: &(impl Validate + Sync)) -> laravel::Result<()> {
        match values.validate().await {
            Ok(()) => Ok(()),
            Err(ValidationError::Invalid(errors)) => self.add_error(line, errors.into()),
            Err(ValidationError::Failed(error)) => Err(error),
        }
    }

    fn has(&self, line: usize) -> bool {
        self.0.contains_key(&line)
    }

    fn refuse(self) -> laravel::Result<()> {
        if self.0.is_empty() {
            return Ok(());
        }

        let mut errors = InvalidInput::new();
        let more = self.0.len().saturating_sub(MOST_MISTAKES);

        for (line, messages) in self.0.into_iter().take(MOST_MISTAKES) {
            errors.add(format!("lines.{line}"), messages.join(" "));
        }

        if more > 0 {
            errors.add("file", format!("{more} more lines have a mistake."));
        }

        Err(errors.into())
    }
}

/// One line of the file, with only the cells that hold something.
struct Line {
    number: usize,
    cells: HashMap<&'static str, String>,
}

impl Line {
    fn text(&self, column: &str) -> Option<String> {
        self.cells.get(column).cloned()
    }

    /// Read a cell with `parse`, or say how to write it.
    fn read<T>(
        &self,
        column: &str,
        hint: &str,
        mistakes: &mut Mistakes,
        parse: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        let text = self.cells.get(column)?;
        let value = parse(text);

        if value.is_none() {
            mistakes.add(self.number, format!("{column} \"{text}\" isn't clear. {hint}"));
        }

        value
    }

    fn money(&self, column: &str, mistakes: &mut Mistakes) -> Option<i64> {
        self.read(
            column,
            "Write only the amount, such as 2500 or 2,500.50.",
            mistakes,
            centavos,
        )
    }

    fn number(&self, column: &str, mistakes: &mut Mistakes) -> Option<i32> {
        self.read(column, "Write a whole number.", mistakes, |text| text.parse().ok())
    }

    fn time(&self, column: &str, mistakes: &mut Mistakes) -> Option<String> {
        self.read(column, "Write it as 08:00 or 1:30 PM.", mistakes, clock_time)
    }

    fn day(&self, column: &str, order: DateOrder, mistakes: &mut Mistakes) -> Option<Date> {
        self.read(
            column,
            "Write it as 2027-01-31, or choose above how your file writes dates.",
            mistakes,
            |text| day(text, order),
        )
    }
}

fn read(kind: Kind, file: &[u8]) -> laravel::Result<Vec<Line>> {
    let refuse = |message: String| -> laravel::Result<Vec<Line>> {
        let mut errors = InvalidInput::new();
        errors.add("file", message);

        Err(errors.into())
    };

    if file.starts_with(b"PK") {
        return refuse("This is an Excel file. In Excel, choose Save As and \"CSV UTF-8\", and send that file.".into());
    }

    let Ok(text) = std::str::from_utf8(file) else {
        return refuse(
            "We can't read some letters in this file. In Excel, choose Save As and \"CSV UTF-8\", and send that file."
                .into(),
        );
    };
    let text = text.trim_start_matches('\u{feff}');
    // Excel writes semicolons in countries that write 1,5 for one and a half...
    let titles = text.lines().next().unwrap_or_default();
    let delimiter = b",;\t"
        .iter()
        .copied()
        .max_by_key(|delimiter| titles.bytes().filter(|byte| byte == delimiter).count())
        .unwrap_or(b',');
    let mut records = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .delimiter(delimiter)
        .from_reader(text.as_bytes())
        .into_records();
    let columns = kind.columns();
    let mut order = Vec::new();

    for title in records.next().transpose()?.iter().flatten() {
        let known = columns.iter().find(|column| column.name.eq_ignore_ascii_case(title));

        match known {
            Some(column) if order.contains(&Some(column.name)) => {
                return refuse(format!("The column \"{title}\" is there twice."));
            }
            Some(column) => order.push(Some(column.name)),
            None if title.is_empty() => order.push(None),
            // What we left out in silence would look as if it was saved...
            None => return refuse(format!("We don't know the column \"{title}\". Rename it or remove it.")),
        }
    }

    let missing: Vec<&str> = columns
        .iter()
        .filter(|column| column.is_required && !order.contains(&Some(column.name)))
        .map(|column| column.name)
        .collect();

    if !missing.is_empty() {
        return refuse(format!(
            "The first line must name the columns. Missing: {}.",
            missing.join(", ")
        ));
    }

    let mut lines = Vec::new();

    for (index, record) in records.enumerate() {
        let cells: HashMap<&'static str, String> = record?
            .iter()
            .zip(&order)
            .filter_map(|(cell, column)| Some(((*column)?, cell.to_owned())))
            .filter(|(_, cell)| !cell.is_empty())
            .collect();

        if !cells.is_empty() {
            // The first line has the titles, and people count from one...
            lines.push(Line {
                number: index + 2,
                cells,
            });
        }
    }

    if lines.is_empty() {
        return refuse("This file has no lines under the titles.".into());
    }

    if lines.len() > MOST_LINES {
        return refuse(format!(
            "This file has {} lines. Split it into files of at most {MOST_LINES}.",
            lines.len()
        ));
    }

    Ok(lines)
}

/// "₱2,500.50" as 250050. Nothing for anything unclear, such as "2.500,50".
fn centavos(text: &str) -> Option<i64> {
    let amount: String = text
        .trim_start_matches("PHP")
        .trim_start_matches('₱')
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect();
    let (pesos, cents) = amount.split_once('.').unwrap_or((&amount, ""));
    let mut groups = pesos.split(',');
    let first = groups.next()?;
    let is_grouped = pesos.contains(',');

    if first.is_empty()
        || (is_grouped && first.len() > 3)
        || groups.any(|group| group.len() != 3)
        || cents.len() > 2
        || !pesos.bytes().all(|byte| byte.is_ascii_digit() || byte == b',')
        || !cents.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }

    format!("{}{cents:0<2}", pesos.replace(',', "")).parse().ok()
}

/// "8:00", "08:00:00" and "1:30 PM" as "08:00", "08:00" and "13:30". Excel writes them all.
fn clock_time(text: &str) -> Option<String> {
    let text = text.to_uppercase();

    ["%H:%M", "%H:%M:%S", "%I:%M %p", "%I:%M:%S %p", "%I:%M%p"]
        .iter()
        .find_map(|format| Time::strptime(format, &text).ok())
        .map(|time| time.strftime("%H:%M").to_string())
}

fn day(text: &str, order: DateOrder) -> Option<Date> {
    if let Ok(day) = Date::strptime("%Y-%m-%d", text) {
        return Some(day);
    }

    let parts: Vec<i16> = text
        .split(['/', '-', '.'])
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    let [first, second, third] = parts[..] else {
        return None;
    };
    let (year, month, day) = match order {
        DateOrder::YearFirst => (first, second, third),
        DateOrder::DayFirst => (third, second, first),
        DateOrder::MonthFirst => (third, first, second),
    };

    // A year of two digits could be the last century or this one...
    if year < 1000 {
        return None;
    }

    Date::new(year, month.try_into().ok()?, day.try_into().ok()?).ok()
}

fn same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

#[derive(Validate, Fill)]
#[fills(TourPackage)]
struct PackageLine {
    #[validate(required, max_length(150))]
    title: String,
    slug: String,
    #[validate(max_length(1000))]
    summary: Option<String>,
    #[validate(max_length(60))]
    place: Option<String>,
    #[validate(max_length(255), label = "meeting point")]
    meeting_point: Option<String>,
    departure_time: Option<String>,
    #[validate(min_value(0), max_value(100_000_000), label = "price")]
    base_price_centavos: i64,
    #[validate(min_value(1), max_value(1000), label = "minimum guests")]
    min_pax: i32,
    #[validate(gte(min_pax), max_value(1000), label = "maximum guests")]
    max_pax: i32,
}

/// Every package starts as a draft, because guests need more than a line of a spreadsheet can say.
async fn packages(actor: &User, lines: &[Line], mistakes: &mut Mistakes) -> laravel::Result<usize> {
    let mut known = TourPackage::query().order_by(TourPackage::id.asc()).get().await?;

    for line in lines {
        let title = line.text("Title");
        let price = line.money("Price", mistakes);
        let time = line.time("Departure time", mistakes);
        let min_pax = line.number("Minimum guests", mistakes).unwrap_or(1);
        let max_pax = line.number("Maximum guests", mistakes);

        if title.is_none() {
            mistakes.add(line.number, "Title is empty.");
        }

        if !line.cells.contains_key("Price") {
            mistakes.add(line.number, "Price is empty.");
        }

        let (Some(title), Some(price)) = (title, price) else {
            continue;
        };

        if known.iter().any(|package| same(&package.title, &title)) {
            mistakes.add(line.number, format!("There is already a package named {title}."));
            continue;
        }

        let place = line.text("Place").map(|place| {
            let used = known.iter().filter_map(|package| package.place.as_ref());
            used.into_iter()
                .find(|used| same(used, &place))
                .cloned()
                .unwrap_or(place)
        });
        let values = PackageLine {
            slug: free_slug(&title, &known),
            title,
            summary: line.text("Summary"),
            place,
            meeting_point: line.text("Meeting point"),
            departure_time: time,
            base_price_centavos: price,
            min_pax,
            max_pax: max_pax.unwrap_or(min_pax.max(12)),
        };
        mistakes.check(line.number, &values).await?;

        if mistakes.has(line.number) {
            continue;
        }

        let package = create!(TourPackage {
            itinerary: Vec::new(),
            inclusions: Vec::new(),
            exclusions: Vec::new(),
            extra_rates: Vec::new(),
            downpayment_type: DownpaymentType::Percent,
            downpayment_percent: 30,
            non_refundable_centavos: 0,
            booking_cutoff_hours: 24,
            decision_days: 7,
            ..&values
        })
        .await?;
        audit::created(Some(actor), AuditAction::PackageCreated, &package).await?;
        known.push(package);
    }

    Ok(lines.len())
}

/// The title as a web address, with a number when another package has it.
fn free_slug(title: &str, known: &[TourPackage]) -> String {
    let slug = Some(title.ascii().slug()).filter(|slug| !slug.is_empty());
    let slug = slug.unwrap_or_else(|| "trip".to_owned());

    std::iter::once(slug.clone())
        .chain((2..).map(|number| format!("{slug}-{number}")))
        .find(|slug| known.iter().all(|package| package.slug != *slug))
        .unwrap_or(slug)
}

/// Find the package that a line is about, or say why it can't be used.
fn find_package<'a>(line: &Line, packages: &'a [TourPackage], mistakes: &mut Mistakes) -> Option<&'a TourPackage> {
    let Some(title) = line.text("Package") else {
        mistakes.add(line.number, "Package is empty.");
        return None;
    };
    let found = packages.iter().find(|package| same(&package.title, &title));

    if found.is_none() {
        mistakes.add(line.number, format!("There is no package named {title}."));
    }

    found
}

async fn open_packages() -> laravel::Result<Vec<TourPackage>> {
    TourPackage::query()
        .filter(TourPackage::status.ne(PackageStatus::Archived))
        .order_by(TourPackage::id.asc())
        .get()
        .await
}

/// Departures that are still to come and weren't called off.
async fn departures_to_come() -> laravel::Result<Vec<Departure>> {
    Departure::query()
        .with(Departure::tour_package)
        .filter(
            Departure::departs_on.ge(philippine_time::today()?)
                & Departure::status.is_not_in([DepartureStatus::Cancelled, DepartureStatus::Moved]),
        )
        .order_by(Departure::id.asc())
        .get()
        .await
}

#[derive(Validate, Fill)]
#[fills(Departure)]
struct DepartureLine {
    tour_package_id: u64,
    departs_on: Date,
    departure_time: String,
    #[validate(min_value(1), max_value(1000), label = "minimum guests")]
    min_pax: i32,
    #[validate(gte(min_pax), max_value(1000), label = "seats")]
    capacity: i32,
    #[validate(min_value(100), max_value(100_000_000), label = "price")]
    own_price_centavos: Option<i64>,
    decision_on: Date,
}

/// Every departure starts as a draft. On sale at once, the site could sell a seat that a booking in the next file has.
async fn add_departures(
    actor: &User,
    dates: DateOrder,
    lines: &[Line],
    mistakes: &mut Mistakes,
) -> laravel::Result<usize> {
    let packages = open_packages().await?;
    let mut known: Vec<(u64, Date, String)> = departures_to_come()
        .await?
        .into_iter()
        .map(|departure| {
            (
                departure.tour_package_id,
                departure.departs_on,
                departure.departure_time,
            )
        })
        .collect();

    for line in lines {
        let package = find_package(line, &packages, mistakes);
        let day = line.day("Date", dates, mistakes);
        let time = line.time("Time", mistakes);
        let capacity = line.number("Seats", mistakes);
        let min_pax = line.number("Minimum guests", mistakes);
        let price = line.money("Price", mistakes);

        if !line.cells.contains_key("Date") {
            mistakes.add(line.number, "Date is empty.");
        }

        let (Some(package), Some(departs_on)) = (package, day) else {
            continue;
        };
        let Some(departure_time) = time.or_else(|| package.departure_time.clone()) else {
            mistakes.add(
                line.number,
                format!("{} has no departure time, so write one here.", package.title),
            );
            continue;
        };

        if philippine_time::moment(departs_on, &departure_time)? <= laravel::now().timestamp() {
            mistakes.add(line.number, "This trip has already left.");
        }

        if let Some(message) = departures::blackout_message(departs_on).await? {
            mistakes.add(line.number, message);
        }

        let key = (package.id, departs_on, departure_time.clone());

        if known.contains(&key) {
            mistakes.add(
                line.number,
                "There is already a departure of this package at this time.",
            );
        }

        let capacity = capacity.unwrap_or(package.max_pax);
        let values = DepartureLine {
            tour_package_id: package.id,
            departs_on,
            departure_time,
            min_pax: min_pax.unwrap_or(package.min_pax.min(capacity)),
            capacity,
            own_price_centavos: price,
            // Close to the trip, the decision is due today, as on the page...
            decision_on: (departs_on - i64::from(package.decision_days).days())
                .max(philippine_time::today()?.min(departs_on)),
        };
        mistakes.check(line.number, &values).await?;

        if mistakes.has(line.number) {
            continue;
        }

        let mut departure = create!(Departure { ..&values }).await?;
        departure.load(Departure::tour_package).await?;
        audit::created(Some(actor), AuditAction::DepartureCreated, &departure).await?;
        known.push(key);
    }

    Ok(lines.len())
}

#[derive(Validate)]
struct GuestLine {
    #[validate(max_length(100), label = "first name")]
    first_name: Option<String>,
    #[validate(max_length(100), label = "last name")]
    last_name: Option<String>,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(40), PhoneNumber, label = "phone")]
    contact_number: Option<String>,
    #[validate(Birthday)]
    birthday: Option<String>,
    #[validate(max_length(2000))]
    note: Option<String>,
    nationality: Option<String>,
    rate_name: Option<String>,
    price: Option<i64>,
}

/// The lines of one booking, and the departure it is for.
struct Group {
    number: String,
    departure_id: u64,
    is_draft: bool,
    /// The number of each guest's line, with the guest.
    guests: Vec<(usize, GuestLine)>,
}

async fn add_bookings(
    actor: &User,
    dates: DateOrder,
    lines: &[Line],
    mistakes: &mut Mistakes,
) -> laravel::Result<usize> {
    let mut groups = group_bookings(dates, lines, mistakes).await?;
    // Everyone who locks several departures does it in this order, so nobody waits for each other forever...
    groups.sort_by_key(|group| group.departure_id);
    let count = groups.len();

    for group in groups {
        let first_line = group.guests[0].0;

        if group.guests.iter().any(|(line, _)| mistakes.has(*line)) {
            continue;
        }

        // One that doesn't fit must not hide the mistakes after it, so each has a savepoint...
        if let Err(error) = Box::pin(add_booking(actor, group)).await {
            mistakes.add_error(first_line, error)?;
        }
    }

    Ok(count)
}

async fn group_bookings(dates: DateOrder, lines: &[Line], mistakes: &mut Mistakes) -> laravel::Result<Vec<Group>> {
    let packages = open_packages().await?;
    let departures = departures_to_come().await?;
    let mut groups: Vec<Group> = Vec::new();

    for line in lines {
        let Some(number) = line.text("Booking") else {
            mistakes.add(line.number, "Booking is empty.");
            continue;
        };
        let guest = guest_of(line, dates, mistakes).await?;
        let position = groups.iter().position(|group| group.number == number);

        // The next guests can leave the trip out, because their first line says it...
        let departure = if position.is_some() && !line.cells.contains_key("Package") && !line.cells.contains_key("Date")
        {
            None
        } else {
            let package = find_package(line, &packages, mistakes);
            let day = line.day("Date", dates, mistakes);
            let time = line.time("Time", mistakes);

            if !line.cells.contains_key("Date") {
                mistakes.add(line.number, "Date is empty.");
            }

            let (Some(package), Some(day)) = (package, day) else {
                continue;
            };
            let found: Vec<&Departure> = departures
                .iter()
                .filter(|departure| {
                    departure.tour_package_id == package.id
                        && departure.departs_on == day
                        && time.as_ref().is_none_or(|time| *time == departure.departure_time)
                })
                .collect();

            match found[..] {
                [departure] => Some(departure),
                [] => {
                    mistakes.add(
                        line.number,
                        format!(
                            "{} has no departure then. Read in your departures first.",
                            package.title
                        ),
                    );
                    continue;
                }
                _ => {
                    mistakes.add(
                        line.number,
                        format!("{} leaves more than once that day. Add the time.", package.title),
                    );
                    continue;
                }
            }
        };

        if let (Some(departure), Some(name)) = (departure, &guest.rate_name)
            && find_rate(&departure.rates(), Some(name)).is_none()
        {
            mistakes.add(
                line.number,
                format!("{} has no price named {name}.", departure.tour_package.title),
            );
        }

        match (position, departure) {
            (Some(position), departure) => {
                let group = &mut groups[position];

                if departure.is_some_and(|departure| departure.id != group.departure_id) {
                    mistakes.add(
                        line.number,
                        format!("Booking {number} is for another trip on an earlier line."),
                    );
                }

                group.guests.push((line.number, guest));
            }
            (None, Some(departure)) => {
                if guest.last_name.is_none() {
                    mistakes.add(line.number, "Last name is empty.");
                }

                if guest.email.is_none() && guest.contact_number.is_none() {
                    mistakes.add(line.number, "The first guest needs an email or a phone number.");
                }

                groups.push(Group {
                    number,
                    departure_id: departure.id,
                    is_draft: departure.status == DepartureStatus::Draft,
                    guests: vec![(line.number, guest)],
                });
            }
            (None, None) => {}
        }
    }

    Ok(groups)
}

async fn guest_of(line: &Line, dates: DateOrder, mistakes: &mut Mistakes) -> laravel::Result<GuestLine> {
    let nationality = line.read(
        "Nationality",
        "Write the country as two letters, such as PH.",
        mistakes,
        |text| {
            let code = text.to_uppercase();

            COUNTRIES
                .split_whitespace()
                .any(|country| country == code)
                .then_some(code)
        },
    );
    let guest = GuestLine {
        first_name: line.text("First name"),
        last_name: line.text("Last name"),
        email: line.text("Email").map(|email| email.to_lowercase()),
        contact_number: line.text("Phone"),
        birthday: line.day("Birthday", dates, mistakes).map(|day| day.to_string()),
        note: line.text("Note"),
        nationality,
        rate_name: line.text("Price name"),
        price: line.money("Price", mistakes),
    };
    mistakes.check(line.number, &guest).await?;

    // Excel turns a long number into this, and the last digits are gone...
    if guest
        .contact_number
        .as_ref()
        .is_some_and(|number| number.contains("E+"))
    {
        mistakes.add(
            line.number,
            "The phone number was cut short. Format that column as text in your spreadsheet.",
        );
    }

    Ok(guest)
}

/// A seat is taken as for any other booking, so one that is gone is refused.
async fn add_booking(actor: &User, group: Group) -> laravel::Result<()> {
    db::transaction(async |_| {
        let is_known = Booking::query()
            .filter(Booking::old_reference.eq(&group.number))
            .exists()
            .await?;

        if is_known {
            invalid!(booking => format!("Booking {} is here already.", group.number));
        }

        // On sale from the same moment that these seats are taken, and not a moment before...
        if group.is_draft && departures::lock(group.departure_id).await?.status == DepartureStatus::Draft {
            Box::pin(departures::schedule(actor, group.departure_id)).await?;
        }

        let lead = &group.guests[0].1;
        let notes: Vec<&str> = group
            .guests
            .iter()
            .filter_map(|(_, guest)| guest.note.as_deref())
            .collect();
        let mut booking = Box::pin(bookings::create(
            Some(actor),
            group.departure_id,
            NewBooking {
                source: BookingSource::Imported,
                agent_id: None,
                affiliate_code: None,
                rate_names: group.guests.iter().map(|(_, guest)| guest.rate_name.clone()).collect(),
                prices: group.guests.iter().map(|(_, guest)| guest.price).collect(),
                extras: Vec::new(),
                first_name: lead.first_name.clone(),
                last_name: lead.last_name.clone().unwrap_or_default(),
                customer_id: None,
                email: lead.email.clone(),
                contact_number: lead.contact_number.clone(),
                seats: Seats::Confirm,
                over_capacity_reason: None,
            },
        ))
        .await?;
        update!(booking {
            old_reference: group.number.as_str(),
            office_note: Some(notes.join("\n")).filter(|note| !note.is_empty()),
        })
        .await?;
        let guests = booking.guests().order_by(Guest::id.asc()).get().await?;

        for (mut guest, (_, details)) in guests.into_iter().zip(&group.guests) {
            let birthday = details.birthday.as_deref().map(str::parse::<Date>).transpose()?;
            update!(guest {
                first_name: details.first_name.clone(),
                last_name: details.last_name.clone(),
                email: details.email.clone(),
                contact_number: details.contact_number.clone(),
                nationality: details.nationality.clone(),
                birthday: birthday.map(BirthDate),
            })
            .await?;
        }

        Ok(())
    })
    .await
}
