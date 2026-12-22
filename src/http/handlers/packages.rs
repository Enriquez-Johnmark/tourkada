use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, invalid};

use crate::actions::{self, audit, guest_emails, package_photos};
use crate::models::{
    AuditAction, DownpaymentType, ExtraRate, FeeStep, ItineraryDay, PackageStatus, PortalPolicy, TourPackage, User,
};
use crate::rules::FeeTable;
use crate::tenancy;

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
    #[validate(date_format("%H:%M"))]
    departure_time: Option<String>,
    #[validate(date_format("%H:%M"))]
    arrival_time: Option<String>,
    #[validate(required, min_value(0), max_value(100_000_000), label = "price per person")]
    base_price_centavos: i64,
    #[serde(default)]
    #[validate(max_items(10))]
    extra_rates: Vec<ExtraRate>,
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

        Ok(rules.field("slug", [unique.into(), Rule::regex("^[a-z0-9]+(-[a-z0-9]+)*$")?]))
    }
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
        props! { "company_fees" => company.cancellation_fees },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<PackageForm>,
) -> laravel::Result<Redirect> {
    let package = db::transaction(async |_| {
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

    Ok(inertia::render(
        "packages/Edit",
        props! {
            "package" => package,
            "photos" => photos,
            "missing" => missing,
            "company_fees" => company.cancellation_fees,
            "affected_bookings" => affected,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    package: TourPackage,
    Valid(form): Valid<PackageForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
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
