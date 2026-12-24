use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::online_bookings::{self, GuestDetails, OnlineBooking, max_guests};
use crate::actions::payments::{self, Money};
use crate::actions::visits::{self, Step};
use crate::actions::{discounts, news, online_payments, pickups, rides, seats};
use crate::http::handlers::public::{self, my_bookings, tours};
use crate::models::{Booking, Departure, DepartureStatus, PackageStatus};
use crate::rules::PhoneNumber;
use crate::tenancy;
use crate::{connection, countries};

/// Where the session keeps the booking that was just made.
pub const BOOKED: &str = "booked";

#[laravel::query]
pub struct CodeQuery {
    /// An affiliate code to check. A link can carry one too.
    code: Option<String>,
    /// What the link to a private trip has.
    private: Option<String>,
    /// How many are coming, as chosen on the trip's page.
    guests: Option<i64>,
}

#[laravel::input]
#[validate(anyone)]
pub struct CheckoutForm {
    #[validate(required)]
    guests: Vec<GuestDetails>,
    #[validate(required, max_length(150), label = "name")]
    emergency_contact_name: String,
    #[validate(required, max_length(40), PhoneNumber, label = "contact number")]
    emergency_contact_number: String,
    #[validate(max_length(1000), label = "request")]
    guest_request: Option<String>,
    #[validate(max_length(100), label = "pick-up")]
    pickup_place: Option<String>,
    #[validate(max_length(20), label = "affiliate code")]
    affiliate_code: Option<String>,
    #[validate(accepted.message("Read the terms and tick the box to book."))]
    accepts_terms: bool,
    #[validate(required)]
    offer: String,
    #[validate(required)]
    total_centavos: i64,
    #[serde(default)]
    wants_news: bool,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

impl CheckoutForm {
    /// Who wants news too, if they do.
    pub fn news_for(&self) -> Option<String> {
        self.guests
            .first()
            .and_then(|lead| lead.email.clone())
            .filter(|_| self.wants_news)
    }

    pub fn into_booking(self) -> OnlineBooking {
        OnlineBooking {
            guests: self.guests,
            emergency_contact_name: self.emergency_contact_name,
            emergency_contact_number: self.emergency_contact_number,
            guest_request: self.guest_request,
            pickup_place: self.pickup_place,
            affiliate_code: self.affiliate_code,
            offer: self.offer,
            total_centavos: self.total_centavos,
        }
    }
}

pub async fn create(
    mut departure: Departure,
    Query(query): Query<CodeQuery>,
    request: Request,
) -> laravel::Result<Page> {
    departure.load(Departure::tour_package).await?;
    let package = &departure.tour_package;
    let company = tenancy::company().await?;

    if departure.status == DepartureStatus::Draft
        || package.status != PackageStatus::Published
        || !departure.opens_with(query.private.as_deref())
    {
        return Err(laravel::abort(404));
    }

    // A private trip has no page that people can find...
    if !departure.is_private {
        visits::count(&request, package.id, Step::Started).await?;
    }

    let left = i64::from(departure.capacity) - seats::taken_on(&departure).await?.total();
    let countries = countries::codes();

    Ok(inertia::render(
        "public/Checkout",
        props! {
            "photo" => tours::photos_of([package.id]).await?.remove(&package.id).and_then(|photos| photos.into_iter().next()),
            "tour" => json!({ "slug": package.slug, "title": package.title, "meeting_point": package.meeting_point }),
            "boat" => None::<u64>,
            "date" => tours::date(&departure, left)?,
            "guests" => query.guests.unwrap_or(1).min(left).clamp(1, i64::try_from(max_guests(&departure)?)?),
            "can_book" => company.takes_online_bookings,
            "offers_news" => company.sends_news,
            "held_until" => (laravel::now().timestamp() + 24.hours()).min(departure.booking_cutoff()?),
            "max_guests" => max_guests(&departure)?,
            "is_private" => departure.is_private,
            "rates" => departure.rates(),
            "extras" => &package.extras,
            "local_fees" => &package.local_fees,
            "pickups" => pickups::offered(&departure)?,
            "code" => checked_code(query.code.as_deref()).await?,
            "offer" => online_bookings::offer(&company, &departure),
            "terms" => tours::terms(&company, package),
            "countries" => countries,
        },
    ))
}

pub async fn store(
    departure: Departure,
    session: Session,
    Query(query): Query<CodeQuery>,
    input: ValidRequest<CheckoutForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    laravel::abort_unless(departure.opens_with(query.private.as_deref()), 404)?;
    let max_guests = max_guests(&departure)?;
    let from = check(&request, &form, max_guests).await?;
    let news_for = form.news_for();
    let booking = online_bookings::create(departure.id, &from, form.into_booking()).await?;

    thank(&session, &booking, news_for).await
}

/// Refuse a form that can't become a booking, whatever it books. Answers the connection it came from.
pub async fn check(request: &Request, form: &CheckoutForm, max_guests: usize) -> laravel::Result<String> {
    let from = refuse_programs(request, form.website.as_deref()).await?;

    let Some(lead) = form.guests.first().filter(|_| form.guests.len() <= max_guests) else {
        invalid!(guests => format!("Book for 1 to {max_guests} guests. Contact us for a larger group."));
    };

    refuse_unreachable("guests.0", lead)?;

    Ok(from)
}

/// Refuse whoever books too often, or fills in the field that people never see. Answers the connection it came from.
pub async fn refuse_programs(request: &Request, website: Option<&str>) -> laravel::Result<String> {
    let from = connection::of(request);

    // An error page would lose everything they typed, so it is an error on the form...
    if rate_limit::attempt(&format!("online-bookings:{from}"), Limit::per(10, 1.hour()))
        .await?
        .is_err()
    {
        invalid!(status => "There were too many bookings from your connection. Wait a few minutes, or contact us.");
    }

    if website.is_some() {
        invalid!(status => "We couldn't take this booking. Contact us and we'll help.");
    }

    Ok(from)
}

/// Go to the page that says what they booked.
pub async fn thank(session: &Session, booking: &Booking, news_for: Option<String>) -> laravel::Result<Redirect> {
    if let Some(email) = news_for
        && tenancy::company().await?.sends_news
    {
        news::ask(&email).await?;
    }

    session.put(BOOKED, booking.id);
    my_bookings::remember(session, booking.id);
    // On a shared computer, the back button must not bring the filled-in form back...
    inertia::clear_history()?;

    Ok(redirect!(show))
}

/// What a promo code gives, if someone typed one.
pub async fn checked_code(typed: Option<&str>) -> laravel::Result<Option<Value>> {
    let Some(text) = typed.map(str::trim).filter(|code| !code.is_empty()) else {
        return Ok(None);
    };
    let found = discounts::active_code(text).await?;
    let discount = match &found {
        Some(code) => discounts::of_code(code).await?,
        None => None,
    };

    Ok(Some(json!({
        "text": text,
        "is_known": found.is_some(),
        "discount": discount,
    })))
}

/// The lead guest hears about the booking, so we have to be able to reach them.
pub fn refuse_unreachable(prefix: &str, lead: &GuestDetails) -> laravel::Result<()> {
    for (field, value, problem) in [
        (
            "email",
            &lead.email,
            "Enter an email address. We send your booking there.",
        ),
        ("contact_number", &lead.contact_number, "Enter a number we can call."),
        ("address", &lead.address, "Enter the lead guest's address."),
    ] {
        if value.is_none() {
            invalid!(format!("{prefix}.{field}") => problem);
        }
    }

    Ok(())
}

/// What the customer sees after booking. It reads the booking from the session, so it can be opened again but never
/// by someone who guesses an address.
pub async fn show(session: Session) -> laravel::Result<Response> {
    let booking = match session.get::<u64>(BOOKED) {
        Some(id) => {
            Booking::query()
                .with((
                    Booking::guests,
                    Booking::payments,
                    Booking::departure.with(Departure::tour_package),
                ))
                .filter(Booking::id.eq(id))
                .first()
                .await?
        }
        None => None,
    };
    let Some(booking) = booking else {
        return Ok(redirect!(tours::index).into_response());
    };
    let departure = &booking.departure;
    let lead = booking.guests.iter().find(|guest| guest.is_lead);

    Ok(inertia::render(
        "public/Booked",
        props! {
            "reference" => &booking.reference,
            "state" => booking.state(),
            "held_until" => booking.guests.iter().filter_map(|guest| guest.held_until).min(),
            "email" => lead.and_then(|lead| lead.email.as_ref()),
            "guests" => booking.guests.len(),
            "total_centavos" => booking.total(),
            "pay_url" => payments::link(&booking).await?,
            "pays_online" => online_payments::live().await?.is_some(),
            "money" => Money::of(&booking)?,
            "pickup" => pickups::of(&booking, departure)?,
            "ride" => pickups::ride_of(&booking, departure),
            "way_back" => way_back(&booking).await?,
            "tour" => json!({
                "title": departure.tour_package.title,
                "meeting_point": departure.tour_package.meeting_point,
                "check_in_info": departure.tour_package.check_in_info,
            }),
            "date" => json!({
                "departs_on": departure.departs_on,
                "last_day": departure.last_day(),
                "departure_time": departure.departure_time,
                "time_zone": departure.time_zone,
            }),
        },
    )
    .into_response())
}

/// The ride that takes them back, while guests can book it. Needs the departure.
async fn way_back(booking: &Booking) -> laravel::Result<Option<Value>> {
    if !booking.departure.is_ride() || !tenancy::company().await?.rents_vans {
        return Ok(None);
    }

    let there = rides::of_package(booking.departure.tour_package_id).await?;
    let on_offer = rides::on_offer().await?;

    Ok(rides::way_back(&there, &on_offer).map(|back| {
        let package = &back.tour_package;

        json!({
            "title": package.title,
            "price_centavos": package.base_price_centavos,
            "url": format!("{}?guests={}", public::rides::path(&package.slug), booking.guests.len()),
        })
    }))
}
