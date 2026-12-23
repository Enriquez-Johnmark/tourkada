use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule, invalid};

use crate::actions::{self, audit};
use crate::models::{AuditAction, Company, FeeStep, PortalPolicy, User};
use crate::rules::FeeTable;
use crate::tenancy;

#[laravel::input(fills = Company)]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct SettingsForm {
    #[validate(required, max_length(150), label = "company name")]
    name: String,
    #[transform(lowercase)]
    #[validate(email, max_length(255))]
    contact_email: Option<String>,
    #[validate(max_length(50))]
    contact_phone: Option<String>,
    #[validate(max_length(500))]
    address: Option<String>,
    #[validate(max_length(100), label = "DOT accreditation number")]
    dot_accreditation: Option<String>,
    #[transform(lowercase)]
    #[validate(ReadableColor)]
    brand_color: Option<String>,
    #[validate(max_length(100), label = "sender name")]
    email_sender_name: Option<String>,
    #[validate(max_length(20000))]
    booking_terms: Option<String>,
    #[validate(max_length(20000))]
    cancellation_policy: Option<String>,
    #[validate(max_length(20000))]
    waiver: Option<String>,
    #[validate(required, max_items(8), FeeTable)]
    cancellation_fees: Vec<FeeStep>,
    #[serde(default)]
    takes_online_bookings: bool,
    #[serde(default)]
    asks_for_reviews: bool,
    #[serde(default)]
    takes_private_trips: bool,
    #[serde(default)]
    sends_news: bool,
    #[validate(min_value(12), max_value(120), label = "time")]
    guest_details_months: Option<i32>,
}

/// Customers accept the terms before they book, and the office hears about each booking by email.
fn refuse_unready(form: &SettingsForm) -> laravel::Result<()> {
    if !form.takes_online_bookings {
        return Ok(());
    }

    if form.contact_email.is_none() {
        invalid!(contact_email => "Add an email address first. It's where we tell you about each online booking.");
    }

    if form.booking_terms.is_none() {
        invalid!(booking_terms => "Write your booking terms first. Customers accept them before they book.");
    }

    if form.cancellation_policy.is_none() {
        invalid!(cancellation_policy => "Write your cancellation policy first. Customers accept it before they book.");
    }

    Ok(())
}

/// White text sits on the brand color and the color is used for text on white, so it can't be pale.
struct ReadableColor;

impl ValidationRule for ReadableColor {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(color) = field
            .value
            .and_then(|value| value.as_str())
            .filter(|color| !color.is_empty())
        else {
            return Ok(());
        };

        match contrast_with_white(color) {
            None => Err(field.reject("Enter a color such as #9b2c1f.")),
            Some(contrast) if contrast < 4.5 => {
                Err(field.reject("This color is too light to read with white text. Choose a darker one."))
            }
            Some(_) => Ok(()),
        }
    }
}

/// The WCAG contrast ratio, from 1 to 21.
fn contrast_with_white(color: &str) -> Option<f64> {
    let digits = color
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
    let rgb = u32::from_str_radix(digits, 16).ok()?;
    let linear = |shift: u32| {
        let channel = f64::from((rgb >> shift) & 0xff) / 255.0;

        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0);

    Some(1.05 / (luminance + 0.05))
}

pub async fn edit() -> laravel::Result<Page> {
    let company = tenancy::company().await?;

    Ok(inertia::render(
        "settings/Edit",
        props! { "url" => tenancy::company_url(&company.slug), "company" => company },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<SettingsForm>,
) -> laravel::Result<Redirect> {
    refuse_unready(&form)?;

    db::transaction(async |_| {
        let before = actions::companies::lock(tenancy::company().await?.id).await?;
        let mut company = before.clone();
        update!(company { ..&form }).await?;

        audit::updated(&actor, AuditAction::CompanyUpdated, &before, &company).await
    })
    .await?;

    inertia::flash("toast", "Settings saved.")?;

    Ok(redirect!(edit))
}
