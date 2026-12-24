use std::collections::{BTreeMap, HashSet};

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Rule, Rules, invalid};
use serde::Serialize;

use crate::actions::{self, atomically, audit, guest_emails, package_photos};
use crate::models::{
    ActivityLevel, AuditAction, Company, DateWish, DownpaymentType, Extra, ExtraRate, FeePaid, FeeStep, ItineraryDay,
    LocalFee, PackageStatus, PickupPlace, PortalPolicy, TourPackage, TripReach, User, VideoLink,
};
use crate::rules::{Country, FeeTable};
use crate::videos::Video;
use crate::{countries, philippine_time, tenancy, time_zones};

#[laravel::query]
pub struct PackageFilters {
    status: Option<PackageStatus>,
    #[default]
    search: String,
}

#[laravel::input(fills = TourPackage)]
#[validate(authorize(PortalPolicy::manage_packages), rules = Self::rules)]
pub struct PackageForm {
    #[validate(required, max_length(150))]
    title: String,
    #[transform(lowercase)]
    #[validate(required, max_length(150), label = "web address")]
    slug: String,
    #[validate(max_length(1000))]
    summary: Option<String>,
    #[validate(max_length(60))]
    place: Option<String>,
    #[serde(default = "home")]
    #[validate(Country)]
    country: String,
    /// Needed for a country with several clocks.
    #[serde(default)]
    time_zone: String,
    #[serde(default)]
    #[validate(max_items(5), each(required, max_length(30)))]
    kinds: Vec<String>,
    activity_level: Option<ActivityLevel>,
    #[serde(default)]
    #[validate(max_items(6), each(required, max_length(120)))]
    highlights: Vec<String>,
    #[serde(default)]
    #[validate(max_items(6), each(required, max_length(120)))]
    good_for: Vec<String>,
    #[serde(default)]
    #[validate(max_items(6), each(required, max_length(120)))]
    not_for: Vec<String>,
    #[serde(default)]
    #[validate(max_items(4))]
    videos: Vec<VideoLink>,
    #[serde(default)]
    #[validate(max_items(30))]
    itinerary: Vec<ItineraryDay>,
    #[serde(default)]
    #[validate(max_items(50), each(required, max_length(200)))]
    inclusions: Vec<String>,
    #[serde(default)]
    #[validate(max_items(50), each(required, max_length(200)))]
    exclusions: Vec<String>,
    #[validate(max_length(5000))]
    check_in_info: Option<String>,
    #[validate(max_length(5000))]
    briefing_info: Option<String>,
    #[validate(max_length(255))]
    meeting_point: Option<String>,
    #[serde(default)]
    #[validate(max_items(20))]
    pickup_places: Vec<PickupPlace>,
    #[serde(default)]
    needs_waiver: bool,
    #[validate(date_format("%H:%M"))]
    departure_time: Option<String>,
    #[validate(date_format("%H:%M"))]
    arrival_time: Option<String>,
    #[validate(max_length(2000), label = "message")]
    after_trip_message: Option<String>,
    #[validate(required, min_value(0), max_value(100_000_000), label = "price per person")]
    base_price_centavos: i64,
    #[serde(default)]
    #[validate(max_items(10))]
    extra_rates: Vec<ExtraRate>,
    #[serde(default)]
    #[validate(max_items(10))]
    extras: Vec<Extra>,
    #[serde(default)]
    #[validate(max_items(10))]
    local_fees: Vec<LocalFee>,
    #[validate(required)]
    downpayment_type: DownpaymentType,
    #[validate(
        required_if(downpayment_type, "percent"),
        prohibited_unless(downpayment_type, "percent"),
        between(1, 99)
    )]
    downpayment_percent: Option<i32>,
    #[validate(
        required_if(downpayment_type, "fixed"),
        prohibited_unless(downpayment_type, "fixed"),
        min_value(1),
        lte(base_price_centavos),
        label = "downpayment amount"
    )]
    downpayment_centavos: Option<i64>,
    #[validate(required, min_value(0), lte(base_price_centavos), label = "non-refundable amount")]
    non_refundable_centavos: i64,
    #[validate(max_items(8), FeeTable)]
    cancellation_fees: Option<Vec<FeeStep>>,
    #[validate(required, min_value(1), max_value(1000), label = "minimum guests")]
    min_pax: i32,
    #[validate(required, gte(min_pax), max_value(1000), label = "maximum guests")]
    max_pax: i32,
    #[validate(required, between(0, 2160), label = "booking cutoff")]
    booking_cutoff_hours: i32,
    #[validate(between(1, 365), label = "number of days")]
    booking_opens_days: Option<i32>,
    #[validate(max_length(60), label = "expected time")]
    expected_when: Option<String>,
    #[validate(required, between(0, 90), label = "decision date")]
    decision_days: i32,
    #[validate(max_length(70), label = "search title")]
    seo_title: Option<String>,
    #[validate(max_length(320), label = "search description")]
    seo_description: Option<String>,
    /// What to tell guests who already booked, when their trip changes.
    #[fill(skip)]
    #[validate(max_length(2000), label = "what changed")]
    change_note: Option<String>,
    /// The change is only to the wording, so nobody needs to know.
    #[fill(skip)]
    #[serde(default)]
    is_wording_only: bool,
}

impl PackageForm {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = if request.method() == "POST" {
            Rule::unique(TourPackage::slug)
        } else {
            let package: TourPackage = request.bound().await?;
            Rule::unique(TourPackage::slug).ignore(package.id)
        };

        let zones = time_zones::of(&self.country);

        if zones.len() > 1 && !zones.contains(&self.time_zone.as_str()) {
            invalid!(time_zone => "Choose whose time the trip uses.");
        }

        let is_home = self.country == countries::HOME;

        let mut outside = InvalidInput::new();

        for (day, stops) in self.itinerary.iter().map(|day| &day.stops).enumerate() {
            for (index, stop) in stops.iter().enumerate().filter(|_| is_home) {
                for field in stop.outside_philippines() {
                    outside.add(
                        format!("itinerary.{day}.stops.{index}.{field}"),
                        "This position is outside the Philippines.",
                    );
                }
            }
        }

        if !outside.is_empty() {
            return Err(outside.into());
        }

        let mut videos = HashSet::new();

        for (index, link) in self.videos.iter().enumerate() {
            let Some(video) = Video::read(&link.url) else {
                invalid!(format!("videos.{index}.url") => "Copy the link of one video on YouTube or Vimeo.");
            };

            if !videos.insert(video) {
                invalid!(format!("videos.{index}.url") => "This video is already on the list.");
            }
        }

        // A booking finds its extras by name...
        if distinct(self.extras.iter().map(|extra| extra.name.clone())).len() < self.extras.len() {
            invalid!(extras => "Give each extra its own name.");
        }

        let in_price = self.local_fees.iter().filter(|fee| fee.paid == FeePaid::InPrice);

        if in_price.map(|fee| fee.price_centavos).sum::<i64>() > self.base_price_centavos.max(0) {
            invalid!(local_fees => "The fees in the price are more than the price itself.");
        }

        // ...and its pick-up place too.
        if distinct(self.pickup_places.iter().map(|place| place.name.clone())).len() < self.pickup_places.len() {
            invalid!(pickup_places => "Give each place its own name.");
        }

        Ok(rules.field("slug", [unique.into(), Rule::regex("^[a-z0-9]+(-[a-z0-9]+)*$")?]))
    }
}

fn home() -> String {
    countries::HOME.to_owned()
}

/// The clocks of the countries to choose from. A company in one country still sees whose time its trips use.
fn zones_of(company: &Company) -> BTreeMap<&'static str, Vec<&'static str>> {
    let mut zones: BTreeMap<_, Vec<_>> = BTreeMap::new();

    for (country, zone) in time_zones::all() {
        if country == countries::HOME || company.reach() == TripReach::SeveralCountries {
            zones.entry(country).or_default().push(zone);
        }
    }

    zones
}

/// The countries to choose from. A company in one country never sees the question.
fn countries_of(company: &Company) -> Vec<&'static str> {
    match company.reach() {
        TripReach::SeveralCountries => countries::codes(),
        _ => Vec::new(),
    }
}

/// The places and kinds that the company's packages have.
#[derive(Serialize)]
struct Labels {
    places: Vec<String>,
    kinds: Vec<String>,
}

impl Labels {
    async fn used() -> laravel::Result<Self> {
        let packages = TourPackage::query().order_by(TourPackage::id.asc()).get().await?;
        let mut used = Self {
            places: distinct(packages.iter().filter_map(|package| package.place.clone())),
            kinds: distinct(packages.iter().flat_map(|package| package.kinds.iter().cloned())),
        };
        used.places.sort();
        used.kinds.sort();

        Ok(used)
    }
}

/// Guests would see "Diving" and "diving" as two kinds, so the spelling that is there already wins. A country with one
/// clock leaves nothing to choose.
async fn complete(form: &mut PackageForm) -> laravel::Result<()> {
    if let [zone] = time_zones::of(&form.country)[..] {
        form.time_zone = zone.to_owned();
    } else if form.time_zone.is_empty() {
        form.time_zone = philippine_time::TIME_ZONE.to_owned();
    }

    let used = Labels::used().await?;
    let known = |labels: &[String], label: String| {
        labels
            .iter()
            .find(|used| used.to_lowercase() == label.to_lowercase())
            .cloned()
            .unwrap_or(label)
    };
    form.place = form.place.take().map(|place| known(&used.places, place));
    form.kinds = distinct(
        std::mem::take(&mut form.kinds)
            .into_iter()
            .map(|kind| known(&used.kinds, kind)),
    );

    Ok(())
}

/// The first of each label, whatever its capitals.
pub fn distinct(labels: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();

    labels
        .into_iter()
        .filter(|label| seen.insert(label.to_lowercase()))
        .collect()
}

pub async fn index(Query(filters): Query<PackageFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();

    let mut query = match filters.status {
        Some(status) => TourPackage::query().filter(TourPackage::status.eq(status)),
        None => TourPackage::query().filter(TourPackage::status.ne(PackageStatus::Archived)),
    };

    if !search.is_empty() {
        query = query.filter(TourPackage::title.contains(search));
    }

    let packages = query
        .order_by(TourPackage::title.asc())
        .order_by(TourPackage::id.asc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "packages/Index",
        props! { "packages" => packages, "status" => filters.status, "search" => search },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "packages/Create",
        props! { "countries" => countries_of(&company), "time_zones" => zones_of(&company), "company_fees" => company.cancellation_fees, "labels" => Labels::used().await? },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(mut form): Valid<PackageForm>,
) -> laravel::Result<Redirect> {
    complete(&mut form).await?;
    let package = atomically(async || {
        let package = create!(TourPackage { ..&form }).await?;
        audit::created(Some(&actor), AuditAction::PackageCreated, &package).await?;

        Ok(package)
    })
    .await?;

    inertia::flash("toast", "Package saved as a draft.")?;

    Ok(redirect!(edit, &package))
}

pub async fn edit(package: TourPackage) -> laravel::Result<Page> {
    let missing = package.missing_for_publication();
    let company = tenancy::company().await?;
    let photos = package_photos::all(package.id).await?;
    let affected = guest_emails::affected_by(package.id).await?.len();
    let wishes = DateWish::query()
        .filter(DateWish::tour_package_id.eq(package.id))
        .count()
        .await?;

    Ok(inertia::render(
        "packages/Edit",
        props! {
            "package" => package,
            "photos" => photos,
            "missing" => missing,
            "waiting_for_dates" => wishes,
            "countries" => countries_of(&company),
            "time_zones" => zones_of(&company),
            "company_fees" => company.cancellation_fees,
            "labels" => Labels::used().await?,
            "affected_bookings" => affected,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    package: TourPackage,
    Valid(mut form): Valid<PackageForm>,
) -> laravel::Result<Redirect> {
    complete(&mut form).await?;
    atomically(async || {
        let before = actions::packages::lock(package.id).await?;
        let mut changed = before.clone();
        update!(changed { ..&form }).await?;

        let missing = changed.missing_for_publication();

        if changed.status == PackageStatus::Published && !missing.is_empty() {
            invalid!(status => format!(
                "A published package needs {}. Unpublish it first to remove this.",
                missing.join(", ")
            ));
        }

        audit::updated(&actor, AuditAction::PackageUpdated, &before, &changed).await?;

        if !changed.changes_trip_of(&before)
            || form.is_wording_only
            || guest_emails::affected_by(package.id).await?.is_empty()
        {
            return Ok(());
        }

        let Some(note) = &form.change_note else {
            invalid!(change_note => "Guests already booked this trip. Tell them what changed.");
        };

        guest_emails::itinerary_changed(&actor, package.id, note).await
    })
    .await?;

    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(edit, &package))
}
