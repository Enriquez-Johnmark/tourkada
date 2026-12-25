use laravel::db::Json;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Cover, FeeStep};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CompanyStatus {
    Active,
    /// Nobody can open the company's site until it's reinstated.
    Suspended,
    /// The company has left. Its records and address are kept.
    Closed,
}

/// Something that customers often ask, with the company's answer.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Question {
    #[validate(required, max_length(200))]
    pub question: String,
    /// Markdown.
    #[validate(required, max_length(3000))]
    pub answer: String,
}

/// The fonts, corners and shades of the booking site. `resources/js/lib/themes.ts` describes each one, and
/// `resources/css/app.css` draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Island,
    Lagoon,
    Fiesta,
    Heritage,
}

/// Where a company runs its trips. The menu and the search of its site follow from it, and nothing else does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TripReach {
    OneArea,
    #[default]
    OneCountry,
    SeveralCountries,
}

/// A tour operator that uses Tourkada. The database keeps each company's records apart.
#[model]
pub struct Company {
    pub id: u64,
    pub name: String,
    /// The first part of the company's web address, which never changes.
    pub slug: String,
    #[default]
    pub status: CompanyStatus,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub address: Option<String>,
    pub dot_accreditation: Option<String>,
    pub brand_color: Option<String>,
    #[default]
    pub theme: Theme,
    /// None until the company says it. Read it with `reach`.
    pub trip_reach: Option<TripReach>,
    pub email_sender_name: Option<String>,
    /// The file's name in the company's folder of pictures.
    pub logo: Option<String>,
    pub booking_terms: Option<String>,
    pub cancellation_policy: Option<String>,
    /// What guests sign before a trip that needs it.
    pub waiver: Option<String>,
    #[default]
    pub cancellation_fees: Json<Vec<FeeStep>>,
    /// Days before the trip when everything has to be paid. None means at check-in.
    #[default]
    pub balance_due_days: i32,
    /// Above this much for a booking, only an Admin gives money back. None means that Managers always can.
    pub refund_limit_centavos: Option<i64>,
    /// Whether customers can book on the company's site. Until then it only shows the trips.
    #[default]
    pub takes_online_bookings: bool,
    /// Whether guests get an email after their trip that asks for a review.
    #[default]
    pub asks_for_reviews: bool,
    /// Its site has a form to ask for a trip for one group.
    #[default]
    pub takes_private_trips: bool,
    /// One group can book a whole boat. Until then nobody sees anything about it.
    #[default]
    pub rents_boats: bool,
    /// Guests can book a van with its driver for only themselves.
    #[default]
    pub rents_vans: bool,
    /// Its site sells vouchers that pay for any of its trips. One that is sold works, also after this is off again.
    #[default]
    pub sells_gift_vouchers: bool,
    /// Whether the site asks who wants news by email.
    #[default]
    pub sends_news: bool,
    /// Markdown for the company's own page. The site has that page once there is text.
    pub about: Option<String>,
    /// What it does for the places it goes to and the people there.
    pub impact: Option<String>,
    pub about_photo: Option<Json<Cover>>,
    /// The top of the site's first page. What is empty shows our own words, and the photo of the next trip.
    pub headline: Option<String>,
    pub headline_text: Option<String>,
    pub headline_photo: Option<Json<Cover>>,
    #[default]
    pub questions: Json<Vec<Question>>,
    /// The company as its BIR certificate names it, for receipts. The TIN has the code of the branch at its end.
    pub tax_name: Option<String>,
    pub tax_number: Option<String>,
    pub tax_address: Option<String>,
    pub is_vat_registered: Option<bool>,
    /// A picture of that certificate, which the site shows to everyone.
    pub bir_certificate: Option<Json<Cover>>,
    /// Whether a booking has a payment receipt. The database asks for the tax details first.
    #[default]
    pub gives_receipts: bool,
    /// Trips from this day on count in the list of invoices to write. None means that nobody sees the list.
    pub invoices_since: Option<Date>,
    /// Guests' details are deleted this long after their trip. Kept until someone deletes them when empty.
    pub guest_details_months: Option<i32>,
    /// Until when the Tourkada team may start a visit.
    #[serde(skip)]
    pub support_allowed_until: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// What a new company should fill in before it takes bookings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStep {
    TripReach,
    ContactDetails,
    BrandColor,
    Policies,
    PublishedPackage,
    WaysToPay,
}

impl Company {
    /// Steps still to do, in the order they're shown.
    pub fn missing_setup(&self, has_published_package: bool, has_ways_to_pay: bool) -> Vec<SetupStep> {
        [
            (SetupStep::TripReach, self.trip_reach.is_some()),
            (
                SetupStep::ContactDetails,
                self.contact_email.is_some() && self.contact_phone.is_some(),
            ),
            (SetupStep::BrandColor, self.brand_color.is_some()),
            (
                SetupStep::Policies,
                self.booking_terms.is_some() && self.cancellation_policy.is_some(),
            ),
            (SetupStep::PublishedPackage, has_published_package),
            (SetupStep::WaysToPay, has_ways_to_pay),
        ]
        .into_iter()
        .filter_map(|(step, done)| (!done).then_some(step))
        .collect()
    }

    pub fn reach(&self) -> TripReach {
        self.trip_reach.unwrap_or_default()
    }

    /// What the company chose for the top of its site.
    pub fn first_page(&self) -> Value {
        json!({ "headline": self.headline, "text": self.headline_text, "photo": self.headline_photo })
    }

    /// The sender shown on the company's emails. The address stays ours, so mail providers accept it.
    pub fn sender(&self) -> Address {
        let name = self.email_sender_name.as_ref().unwrap_or(&self.name);

        Address::new(laravel::config().mail.from.email()).with_name(name)
    }
}

#[factory(Company)]
pub struct CompanyFactory;

impl CompanyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Company> {
        let name = fake.unique().last_name();
        let slug = format!("{}-tours", name.to_lowercase());

        create!(Company {
            name: format!("{name} Tours"),
            slug: slug,
        })
    }
}
