use laravel::mail::{Address, Mailable, Message};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::url;
use laravel::view::{ViewData, data, view};

use crate::http::handlers::invitations;
use crate::models::{Guest, GuestEmail, GuestEmailKind, User};
use crate::tenancy;

const INVITATION_HOURS: i64 = 72;

/// Whose name an email carries: the person's company, or Tourkada for its own team.
pub struct Sender {
    pub name: String,
    /// The first part of the web address that links in the email open.
    label: String,
    from: Address,
    reply_to: Option<String>,
    logo: Option<String>,
}

impl Sender {
    pub async fn to(user: &User) -> laravel::Result<Self> {
        if user.is_platform_admin() {
            let config = laravel::config();

            return Ok(Self {
                name: config.app.name.clone(),
                label: tenancy::PLATFORM_LABEL.to_owned(),
                from: config.mail.from.clone(),
                reply_to: None,
                logo: None,
            });
        }

        Self::company().await
    }

    pub async fn company() -> laravel::Result<Self> {
        let company = tenancy::company().await?;

        Ok(Self {
            from: company.sender(),
            logo: company
                .logo
                .map(|file| format!("{}/pictures/{file}", tenancy::company_url(&company.slug))),
            name: company.name,
            label: company.slug,
            reply_to: company.contact_email,
        })
    }

    /// An email with the sender's name, logo and address for replies. Every email starts here.
    fn message(&self, subject: String, template: &str, mut data: ViewData) -> Message {
        data.insert("app_name", &self.name);
        data.insert("app_url", tenancy::company_url(&self.label));
        data.insert("mail_logo", &self.logo);
        data.insert("company", &self.name);

        let message = Message::new()
            .from(self.from.clone())
            .subject(subject)
            .view(view(template, data));

        match &self.reply_to {
            Some(address) => message.reply_to(address),
            None => message,
        }
    }
}

pub struct StaffInvitation {
    sender: Sender,
    name: String,
    pub url: String,
}

impl StaffInvitation {
    pub async fn to(user: &User) -> laravel::Result<Self> {
        let sender = Sender::to(user).await?;

        Ok(Self {
            name: user.name.clone(),
            url: url::temporary_signed_route(
                invitations::show,
                INVITATION_HOURS.hours(),
                (&sender.label, user.id, user.access_version),
            )?,
            sender,
        })
    }
}

impl Mailable for StaffInvitation {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("You're invited to {}", self.sender.name),
            "mail.staff-invitation",
            data! { name => self.name, url => self.url, hours => INVITATION_HOURS },
        ))
    }
}

/// The company's own version of the password email, so staff recognize who sent it.
pub struct PasswordLink {
    pub sender: Sender,
    pub name: String,
    pub url: String,
}

impl Mailable for PasswordLink {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("Choose a new {} password", self.sender.name),
            "mail.password-link",
            data! { name => self.name, url => self.url },
        ))
    }
}

/// Everything a guest reads about their booking.
pub struct GuestMail {
    sender: Sender,
    subject: String,
    /// The first name of who it is for, if we know it.
    name: Option<String>,
    paragraphs: Vec<String>,
    facts: Vec<(&'static str, String)>,
    terms: Vec<(&'static str, String)>,
}

impl GuestMail {
    /// Needs the booking with its guests, departure and package.
    pub async fn about(email: &GuestEmail) -> laravel::Result<Self> {
        let booking = &email.booking;
        let departure = &booking.departure;
        let package = &departure.tour_package;
        let lead = booking.guests.iter().find(|guest| guest.is_lead);
        let mut facts = vec![
            ("Booking", booking.reference.clone()),
            ("Trip", package.title.clone()),
            (
                "Leaves",
                format!(
                    "{}, {} Philippine time",
                    long_day(departure.departs_on),
                    clock(&departure.departure_time)?
                ),
            ),
        ];
        let mut terms = Vec::new();

        if email.kind != GuestEmailKind::Message {
            facts.extend(package.meeting_point.clone().map(|place| ("Meeting point", place)));
        }

        if matches!(email.kind, GuestEmailKind::Confirmation | GuestEmailKind::Reminder) {
            let coming: Vec<String> = booking
                .guests
                .iter()
                .filter(|guest| guest.cancelled_at.is_none())
                .map(|guest| guest.name().unwrap_or_else(|| "A guest without a name yet".to_owned()))
                .collect();
            facts.push(("Guests", coming.join(", ")));
            facts.extend(package.check_in_info.clone().map(|text| ("Check-in", text)));
        }

        if email.kind == GuestEmailKind::Confirmation {
            facts.push(("Total", pesos(booking.total())));
            terms.extend(booking.booking_terms.clone().map(|text| ("Booking terms", text)));
            terms.extend(
                booking
                    .cancellation_policy
                    .clone()
                    .map(|text| ("Cancellation policy", text)),
            );
        }

        Ok(Self {
            sender: Sender::company().await?,
            subject: email.subject.clone(),
            name: lead.and_then(first_name),
            paragraphs: paragraphs(&email.message),
            facts,
            terms,
        })
    }
}

impl Mailable for GuestMail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            self.subject.clone(),
            "mail.guest",
            data! {
                subject => self.subject,
                name => self.name,
                paragraphs => self.paragraphs,
                facts => self.facts,
                terms => self.terms,
            },
        ))
    }
}

/// A day as an email shows it, such as "Tuesday, January 5, 2027".
pub fn long_day(day: Date) -> String {
    day.strftime("%A, %B %-d, %Y").to_string()
}

fn clock(time: &str) -> laravel::Result<String> {
    Ok(Time::strptime("%H:%M", time)?.strftime("%-I:%M %p").to_string())
}

fn pesos(centavos: i64) -> String {
    let whole = (centavos / 100).to_string();
    let mut grouped = String::new();

    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }

        grouped.push(digit);
    }

    format!("₱{grouped}.{:02}", centavos % 100)
}

fn first_name(guest: &Guest) -> Option<String> {
    guest.first_name.clone().or_else(|| guest.last_name.clone())
}

/// What someone typed, split where they left an empty line.
fn paragraphs(text: &str) -> Vec<String> {
    text.replace('\r', "")
        .split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .map(str::to_owned)
        .collect()
}
