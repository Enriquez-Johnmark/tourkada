use std::hash::{DefaultHasher, Hash, Hasher};

use laravel::db::Builder;
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::bookings::{self, NewBooking, RideAddresses, Seats};
use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::payments::{self, Money};
use crate::actions::{atomically, boats, departures, discounts, office_alerts, pickups, rides};
use crate::mail::{long_day, long_moment, pesos};
use crate::models::{
    BirthDate, Booking, BookingSource, Company, Departure, Guest, GuestEmailKind, Rate, SeatState, TourPackage,
};
use crate::tenancy;

/// Larger groups talk to the company first (D-057).
pub const MAX_GUESTS: usize = 10;

/// Someone with the link to a private trip has talked to the company already, so they can take every seat.
pub fn max_guests(departure: &Departure) -> laravel::Result<usize> {
    if departure.is_private {
        return Ok(usize::try_from(departure.capacity)?);
    }

    Ok(MAX_GUESTS)
}

/// One email address can hold seats for this many bookings that nobody confirmed yet (D-057).
const MAX_WAITING: u64 = 3;

/// One connection can hold this many seats of one departure in a day (D-072).
const MAX_SEATS: Limit = Limit::per_day(10);

/// A guest as the customer describes them. The first one is the lead guest.
#[laravel::input(fills = Guest)]
pub struct GuestDetails {
    #[validate(max_length(100), label = "first name")]
    pub first_name: Option<String>,
    #[validate(required, max_length(100), label = "last name")]
    pub last_name: String,
    #[validate(required, crate::rules::Birthday, label = "birthday")]
    pub birthday: BirthDate,
    #[validate(required, crate::rules::Country, label = "nationality")]
    pub nationality: String,
    #[validate(max_length(500), label = "address")]
    pub address: Option<String>,
    #[transform(lowercase)]
    #[validate(email, max_length(255), label = "email")]
    pub email: Option<String>,
    #[validate(max_length(40), crate::rules::PhoneNumber, label = "contact number")]
    pub contact_number: Option<String>,
    #[validate(max_length(40), crate::rules::PhoneNumber, label = "WhatsApp number")]
    pub whatsapp_number: Option<String>,
    #[fill(skip)]
    #[validate(max_length(60), label = "price")]
    pub rate_name: Option<String>,
    /// The names of what they add.
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(20), each(max_length(60)))]
    pub extras: Vec<String>,
}

pub struct OnlineBooking {
    pub guests: Vec<GuestDetails>,
    pub emergency_contact_name: String,
    pub emergency_contact_number: String,
    pub guest_request: Option<String>,
    pub pickup_place: Option<String>,
    pub affiliate_code: Option<String>,
    /// What `offer` answered when the customer read the prices and terms.
    pub offer: String,
    pub total_centavos: i64,
}

/// Stands for the prices, terms and fees of a date, so a customer never accepts something that changed meanwhile.
/// Needs the departure's package.
pub fn offer(company: &Company, departure: &Departure) -> String {
    offer_of(company, &departure.tour_package, &departure.rates())
}

/// The same for a boat, whose trip is only made when someone books it.
pub fn offer_of(company: &Company, package: &TourPackage, rates: &[Rate]) -> String {
    let mut hasher = DefaultHasher::new();
    json!([
        rates,
        package.extras,
        package.local_fees,
        company.booking_terms,
        company.cancellation_policy,
        package.cancellation_fees.as_ref().unwrap_or(&company.cancellation_fees),
        package.non_refundable_centavos,
    ])
    .to_string()
    .hash(&mut hasher);

    format!("{:016x}", hasher.finish())
}

/// A ride as a customer books it: one person to write to, and how many come along.
pub struct RideBooking {
    pub guests: i32,
    pub first_name: Option<String>,
    pub last_name: String,
    pub email: String,
    pub contact_number: String,
    pub whatsapp_number: Option<String>,
    pub addresses: RideAddresses,
    pub guest_request: Option<String>,
    pub affiliate_code: Option<String>,
    /// What `offer_of` answered when the customer read the price and terms.
    pub offer: String,
    pub total_centavos: i64,
}

/// One connection can hold this many whole boats in a day (D-137).
const MAX_BOATS: Limit = Limit::per_day(3);

/// And this many rides, because the way back is one of its own (D-143).
const MAX_RIDES: Limit = Limit::per_day(6);

/// Hold a van for a ride until the company confirms it.
pub async fn create_on_ride(
    package_id: u64,
    day: Date,
    time: &str,
    from: &str,
    new: RideBooking,
) -> laravel::Result<Booking> {
    atomically(async || {
        let rides_key = format!("online-rides:{}:{from}", tenancy::company().await?.id);
        let left = rate_limit::check(&rides_key, MAX_RIDES)
            .await?
            .map_or(0, |quota| quota.remaining());

        if left == 0 {
            invalid!(status => "There were too many rides booked from your connection today. Contact us to book.");
        }

        let departure = rides::plan(None, package_id, day, time, new.guests).await?;
        let purchase = Purchase {
            first_name: new.first_name,
            last_name: new.last_name,
            email: new.email,
            contact_number: Some(new.contact_number),
            rate_names: vec![None; usize::try_from(new.guests)?],
            extras: Vec::new(),
            affiliate_code: new.affiliate_code,
            offer: new.offer,
            total_centavos: new.total_centavos,
        };
        let booking = hold(departure.id, from, purchase, async |booking| {
            let mut lead = Guest::query()
                .filter(Guest::booking_id.eq(booking.id) & Guest::is_lead.eq(true))
                .first_or_fail()
                .await?;
            update!(lead {
                whatsapp_number: new.whatsapp_number
            })
            .await?;
            update!(booking {
                pickup_address: new.addresses.pickup_address,
                dropoff_address: new.addresses.dropoff_address,
                flight_number: new.addresses.flight_number,
                guest_request: new.guest_request,
                terms_accepted_at: laravel::now(),
            })
            .await
        })
        .await?;
        rate_limit::hit(&rides_key, MAX_RIDES).await?;

        Ok(booking)
    })
    .await
}

/// Hold a whole boat for a group until the company confirms it, on a trip that is only for them.
pub async fn create_on_boat(
    boat_id: u64,
    package_id: u64,
    day: Date,
    from: &str,
    new: OnlineBooking,
) -> laravel::Result<Booking> {
    atomically(async || {
        let boats_key = format!("online-boats:{}:{from}", tenancy::company().await?.id);
        let left = rate_limit::check(&boats_key, MAX_BOATS)
            .await?
            .map_or(0, |quota| quota.remaining());

        if left == 0 {
            invalid!(status => "There were too many boats booked from your connection today. Contact us to book.");
        }

        if let Some(email) = new.guests.first().and_then(|lead| lead.email.as_ref())
            && has_unpaid_boat(email).await?
        {
            invalid!("guests.0.email" => "This address already has a boat that waits for payment. Pay for it first, or \
                contact us.");
        }

        let departure = boats::plan(None, boat_id, package_id, day).await?;
        let booking = create(departure.id, from, new).await?;
        rate_limit::hit(&boats_key, MAX_BOATS).await?;

        Ok(booking)
    })
    .await
}

/// Hold seats for a customer until the company confirms them. `from` is the connection they book from.
pub async fn create(departure_id: u64, from: &str, new: OnlineBooking) -> laravel::Result<Booking> {
    let Some((lead, email)) = new.guests.first().and_then(|lead| Some((lead, lead.email.clone()?))) else {
        return Err(laravel::abort(422));
    };
    let purchase = Purchase {
        first_name: lead.first_name.clone(),
        last_name: lead.last_name.clone(),
        email,
        contact_number: lead.contact_number.clone(),
        rate_names: new.guests.iter().map(|guest| guest.rate_name.clone()).collect(),
        extras: new.guests.iter().map(|guest| guest.extras.clone()).collect(),
        affiliate_code: new.affiliate_code,
        offer: new.offer,
        total_centavos: new.total_centavos,
    };

    hold(departure_id, from, purchase, async |booking| {
        pickups::refuse_unknown(&booking.departure.tour_package, new.pickup_place.as_deref(), None)?;
        let guests = booking.guests().order_by(Guest::id.asc()).get().await?;

        for (mut guest, details) in guests.into_iter().zip(&new.guests) {
            update!(guest { ..details }).await?;
        }

        update!(booking {
            emergency_contact_name: new.emergency_contact_name,
            emergency_contact_number: new.emergency_contact_number,
            guest_request: new.guest_request,
            pickup_place: new.pickup_place,
            terms_accepted_at: laravel::now(),
        })
        .await
    })
    .await
}

/// What every online booking has, whatever it books.
struct Purchase {
    first_name: Option<String>,
    last_name: String,
    email: String,
    contact_number: Option<String>,
    /// One for each guest, starting with the lead guest.
    rate_names: Vec<Option<String>>,
    extras: Vec<Vec<String>>,
    affiliate_code: Option<String>,
    offer: String,
    total_centavos: i64,
}

/// Hold seats, and let `describe` write down the rest of the booking.
async fn hold(
    departure_id: u64,
    from: &str,
    new: Purchase,
    describe: impl AsyncFnOnce(&mut Booking) -> laravel::Result<()>,
) -> laravel::Result<Booking> {
    atomically(async || {
        let company = tenancy::company().await?;
        let departure = departures::lock(departure_id).await?;

        if !company.takes_online_bookings {
            invalid!(status => "This company doesn't take bookings here. Contact them to book.");
        }

        if departure.booking_cutoff()? <= laravel::now().timestamp() {
            invalid!(status => "Booking for this date has closed. Choose another date, or contact us.");
        }

        if let Some(day) = departure.opens_on()? {
            invalid!(status => format!("Booking for this date opens on {}.", long_day(day)));
        }

        if new.offer != offer(&company, &departure) {
            invalid!(status => "The price or terms just changed. Read them again, then send your booking.");
        }

        if waiting_for(&new.email).await? >= MAX_WAITING {
            let field = if departure.is_ride() { "email" } else { "guests.0.email" };
            invalid!(field.to_owned() => "This address already has bookings that wait for an answer. Contact us to add \
                another one.");
        }

        // Counted under the departure's lock, so bookings at the same moment can't slip past it together...
        let seats_key = format!("online-seats:{}:{from}", departure.id);
        let left = rate_limit::check(&seats_key, MAX_SEATS)
            .await?
            .map_or(0, |quota| quota.remaining());
        let guests = new.rate_names.len();

        if !departure.is_private && usize::try_from(left)? < guests {
            invalid!(status => "There were too many bookings for this date from your connection. Contact us to book.");
        }

        // A code that stopped working never stands in the way of a booking...
        let affiliate_code = match &new.affiliate_code {
            Some(code) => discounts::active_code(code).await?.map(|code| code.code),
            None => None,
        };
        let mut booking = bookings::create(
            None,
            departure.id,
            NewBooking {
                source: BookingSource::Website,
                agent_id: None,
                affiliate_code,
                rate_names: new.rate_names,
                prices: Vec::new(),
                extras: new.extras,
                first_name: new.first_name,
                last_name: new.last_name,
                customer_id: None,
                email: Some(new.email),
                contact_number: new.contact_number,
                seats: Seats::Hold(None),
                over_capacity_reason: None,
            },
        )
        .await?;
        booking.load(Booking::departure.with(Departure::tour_package)).await?;
        describe(&mut booking).await?;
        booking
            .load((
                Booking::guests,
                Booking::agent,
                Booking::payments,
                Booking::departure.with(Departure::tour_package),
            ))
            .await?;

        if booking.total() != new.total_centavos {
            invalid!(status => "The total just changed. Check it, then send your booking.");
        }

        send_emails(&departure, &booking).await?;

        for _ in 0..guests {
            rate_limit::hit(&seats_key, MAX_SEATS).await?;
        }

        Ok(booking)
    })
    .await
}

async fn send_emails(departure: &Departure, booking: &Booking) -> laravel::Result<()> {
    let held_until = booking
        .guests
        .iter()
        .filter_map(|guest| guest.held_until)
        .min()
        .unwrap_or_default();
    let (what, are) = match departure.boat_id {
        Some(_) if departure.is_ride() => ("van", "is"),
        Some(_) => ("boat", "is"),
        None => ("seats", "are"),
    };
    let email = NewEmail {
        kind: GuestEmailKind::Received,
        subject: format!("We received your booking {}", booking.reference),
        message: match payments::link(booking).await? {
            Some(_) => format!(
                "Your {what} {are} held until {}. Pay {} before then to keep your booking, and we confirm your booking as soon as \
                 the money is here.",
                long_moment(held_until)?,
                pesos(Money::of(booking)?.due_now_centavos)
            ),
            None => format!(
                "Your booking isn't confirmed yet. We hold your {what} until {}, and we'll write to you when it is \
                 confirmed.\n\nYou haven't paid anything. We'll tell you how to pay.",
                long_moment(held_until)?
            ),
        },
        once_key: None,
    };
    guest_emails::queue(None, booking, email).await?;

    office_alerts::send(
        booking,
        departure,
        &format!("New online booking {}", booking.reference),
        &format!(
            "Someone booked on your site. Confirm the booking before {}, or its {what} {are} free again.",
            long_moment(held_until)?
        ),
    )
    .await
}

/// Whether this address holds a whole boat that nobody confirmed yet.
async fn has_unpaid_boat(email: &str) -> laravel::Result<bool> {
    waiting(email)
        .filter(Booking::departure.exists_where(Departure::boat_id.is_not_null() & Departure::busy_from.is_null()))
        .exists()
        .await
}

/// Online bookings of this address that hold seats and wait for the company.
async fn waiting_for(email: &str) -> laravel::Result<u64> {
    waiting(email).count().await
}

fn waiting(email: &str) -> Builder<Booking> {
    let now = laravel::now().timestamp();

    Booking::query().filter(
        Booking::source.eq(BookingSource::Website)
            & Booking::guests.exists_where(Guest::email.eq(email) & Guest::is_lead.eq(true))
            & Booking::guests.exists_where(Guest::in_state(SeatState::Held, now)),
    )
}
