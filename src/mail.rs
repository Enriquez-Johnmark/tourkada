use laravel::mail::{Address, Mailable, Message};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};
use laravel::url;
use laravel::view::{ViewData, data, view};
use serde_json::{Value, json};

use crate::actions::email_accounts::SentFor;
use crate::actions::payments::{self, Money};
use crate::actions::pickups::{self, Pickup};
use crate::actions::{extras, gift_vouchers, invoices, one_time_codes, tickets, waivers};
use crate::http::handlers::{date_changes, invitations, public};
use crate::models::{
    Conversation, DateChangeAnswer, Departure, FeePaid, GiftVoucher, Guest, GuestEmail, GuestEmailKind, Newsletter,
    Subscriber, TourPackage, User,
};
use crate::{philippine_time, tenancy, time_zones};

const INVITATION_HOURS: i64 = 72;
const CONVERSATION_LINK_DAYS: i64 = 14;
const REVIEW_LINK_DAYS: i64 = 60;
const DATES_IN_EMAIL: usize = 5;

/// Whose name an email carries: the person's company, or Tourkada for its own team.
pub struct Sender {
    pub name: String,
    /// The first part of the web address that links in the email open.
    label: String,
    from: Address,
    reply_to: Option<String>,
    logo: Option<String>,
    company_id: Option<u64>,
}

impl Sender {
    pub async fn to(user: &User) -> laravel::Result<Self> {
        if user.is_platform_admin() {
            return Ok(Self::team());
        }

        Self::company().await
    }

    fn team() -> Self {
        let config = laravel::config();

        Self {
            name: config.app.name.clone(),
            label: tenancy::PLATFORM_LABEL.to_owned(),
            from: config.mail.from.clone(),
            reply_to: None,
            logo: None,
            company_id: None,
        }
    }

    pub async fn company() -> laravel::Result<Self> {
        let company = tenancy::company().await?;

        Ok(Self {
            company_id: Some(company.id),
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
        let message = match self.company_id {
            Some(id) => message.with(SentFor(id)),
            None => message,
        };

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
    /// Where the guest answers the company's question, if it asks one.
    pub answer_url: Option<String>,
    /// Where the guest writes about the trip, once it is over.
    pub review_url: Option<String>,
    /// The ticket of a confirmed booking.
    pub ticket_url: Option<String>,
    /// Where the guests of this date talk to each other.
    pub group_chat_url: Option<String>,
    /// Where the guests sign the waiver, while one of them still has to.
    pub waiver_url: Option<String>,
    receipt_url: Option<String>,
    /// Where the guest pays, while something is left.
    pub pay_url: Option<String>,
    /// Whether paying is what this email is about.
    pays_first: bool,
    /// A van comes to them, so there is no meeting point.
    is_ride: bool,
    /// Where the guest can look after the booking themselves.
    booking_url: String,
}

impl GuestMail {
    /// Needs the booking with its guests, departure and package. `question` is what the email asks.
    pub async fn about(email: &GuestEmail, question: Option<&DateChangeAnswer>) -> laravel::Result<Self> {
        let sender = Sender::company().await?;
        let booking = &email.booking;
        let departure = &booking.departure;
        let package = &departure.tour_package;
        let lead = booking.guests.iter().find(|guest| guest.is_lead);
        // Anyone can book with someone else's address, so this one repeats nothing that they typed...
        let is_unproven = email.kind == GuestEmailKind::Received;
        let mut facts = vec![
            ("Booking", booking.reference.clone()),
            (if departure.is_ride() { "Ride" } else { "Trip" }, package.title.clone()),
            (
                match email.kind {
                    GuestEmailKind::DateChange | GuestEmailKind::DepartureCancelled | GuestEmailKind::Refund => {
                        "Original date"
                    }
                    GuestEmailKind::AfterTrip | GuestEmailKind::ReviewRequest => "Left",
                    _ if departure.is_ride() => "Pick-up time",
                    _ => "Leaves",
                },
                leaves(departure)?,
            ),
        ];
        let mut terms = Vec::new();

        if let Some(new) = question.and_then(|question| question.date_change.new_departure.as_ref()) {
            facts.push(("New date", leaves(new)?));
        }

        if !matches!(
            email.kind,
            GuestEmailKind::Message
                | GuestEmailKind::Cancelled
                | GuestEmailKind::Refund
                | GuestEmailKind::AfterTrip
                | GuestEmailKind::ReviewRequest
        ) {
            match pickups::of(booking, departure)?.filter(|_| !(departure.is_ride() && is_unproven)) {
                Some(pickup) => facts.push(("Pick-up", waits(&pickup, departure)?)),
                None => facts.extend(package.meeting_point.clone().map(|place| {
                    let label = if departure.is_ride() {
                        "Pick-up"
                    } else {
                        "Meeting point"
                    };

                    (label, place)
                })),
            }

            if departure.is_ride() && !is_unproven {
                facts.extend(
                    booking
                        .dropoff_address
                        .as_deref()
                        .cloned()
                        .map(|place| ("Drop-off", place)),
                );
                facts.extend(
                    booking
                        .flight_number
                        .as_deref()
                        .cloned()
                        .map(|flight| ("Flight", flight)),
                );
            }
        }

        if matches!(
            email.kind,
            GuestEmailKind::Received | GuestEmailKind::Confirmation | GuestEmailKind::Reminder | GuestEmailKind::Moved
        ) {
            let coming: Vec<String> = booking
                .guests
                .iter()
                .filter(|guest| guest.cancelled_at.is_none())
                .map(|guest| guest.name().unwrap_or_else(|| "A guest without a name yet".to_owned()))
                .collect();
            facts.push((
                "Guests",
                if is_unproven || departure.is_ride() {
                    coming.len().to_string()
                } else {
                    coming.join(", ")
                },
            ));
            facts.extend(package.check_in_info.clone().map(|text| ("Check-in", text)));
            let fees: Vec<String> = package
                .fees_paid(FeePaid::OnTheDay)
                .map(|fee| format!("{}, {} each", fee.name, pesos(fee.price_centavos)))
                .collect();

            if !fees.is_empty() {
                facts.push(("To pay there on the day", fees.join("; ")));
            }
        }

        if matches!(email.kind, GuestEmailKind::Received | GuestEmailKind::Confirmation) {
            let extras: Vec<String> = extras::count(booking.guests.iter().filter(|guest| guest.cancelled_at.is_none()))
                .into_iter()
                .map(|(name, count)| {
                    if count == 1 {
                        name.to_owned()
                    } else {
                        format!("{name} × {count}")
                    }
                })
                .collect();

            if !extras.is_empty() {
                facts.push(("Extras", extras.join(", ")));
            }

            facts.push(("Total", pesos(booking.total())));
            terms.extend(booking.booking_terms.clone().map(|text| ("Booking terms", text)));
            terms.extend(
                booking
                    .cancellation_policy
                    .clone()
                    .map(|text| ("Cancellation policy", text)),
            );
        }

        let pays_first = matches!(
            email.kind,
            GuestEmailKind::Received | GuestEmailKind::PaymentRefused | GuestEmailKind::BalanceDue
        );
        let pay_url = if pays_first
            || matches!(
                email.kind,
                GuestEmailKind::Confirmation | GuestEmailKind::Reminder | GuestEmailKind::PaymentAccepted
            ) {
            payments::link(booking).await?
        } else {
            None
        };

        if pay_url.is_some() {
            facts.push(("Left to pay", pesos(Money::of(booking)?.left_centavos)));
        }

        let answer_url = question
            .map(|question| url::signed_route(date_changes::show, (&sender.label, question.id)))
            .transpose()?;
        let review_url = (email.kind == GuestEmailKind::ReviewRequest)
            .then(|| {
                url::temporary_signed_route(
                    public::my_reviews::show,
                    (24 * REVIEW_LINK_DAYS).hours(),
                    (&sender.label, booking.id),
                )
            })
            .transpose()?;

        let ticket_url = if matches!(
            email.kind,
            GuestEmailKind::Confirmation
                | GuestEmailKind::Reminder
                | GuestEmailKind::Moved
                | GuestEmailKind::PaymentAccepted
        ) && tickets::is_valid(booking)?
        {
            Some(tickets::link(booking).await?)
        } else {
            None
        };
        let receipt_url = match email.kind {
            GuestEmailKind::PaymentAccepted | GuestEmailKind::Refund => invoices::receipt_link(booking).await?,
            _ => None,
        };
        let group_chat_url = departure.group_chat_url.clone().filter(|_| ticket_url.is_some());
        let waiver_url = match ticket_url {
            Some(_) => waivers::link(booking).await?,
            None => None,
        };

        Ok(Self {
            is_ride: departure.is_ride(),
            ticket_url,
            group_chat_url,
            waiver_url,
            receipt_url,
            pay_url,
            pays_first,
            booking_url: format!(
                "{}/my-booking?reference={}",
                tenancy::company_url(&sender.label),
                booking.reference
            ),
            sender,
            answer_url,
            review_url,
            subject: email.subject.clone(),
            name: lead.filter(|_| !is_unproven).and_then(first_name),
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
                answer_url => self.answer_url,
                review_url => self.review_url,
                ticket_url => self.ticket_url,
                group_chat_url => self.group_chat_url,
                waiver_url => self.waiver_url,
                receipt_url => self.receipt_url,
                pay_url => self.pay_url,
                pays_first => self.pays_first,
                is_ride => self.is_ride,
                review_days => REVIEW_LINK_DAYS,
                booking_url => self.booking_url,
            },
        ))
    }
}

/// A code that opens something on the site for whoever reads the email.
pub struct OneTimeCode {
    sender: Sender,
    /// What it opens, such as "your booking ABCD2345".
    what: String,
    pub code: String,
}

impl OneTimeCode {
    pub async fn new(what: &str, code: String) -> laravel::Result<Self> {
        Ok(Self {
            sender: Sender::company().await?,
            what: what.to_owned(),
            code,
        })
    }
}

impl Mailable for OneTimeCode {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("{} is your code for {}", self.code, self.sender.name),
            "mail.one-time-code",
            data! { code => self.code, what => self.what, minutes => one_time_codes::MINUTES },
        ))
    }
}

/// What a customer reads about their question, with a link that opens the conversation.
pub struct ConversationMail {
    sender: Sender,
    pub subject: String,
    paragraphs: Vec<String>,
    reference: String,
    pub url: String,
}

impl ConversationMail {
    pub async fn received(conversation: &Conversation) -> laravel::Result<Self> {
        let sender = Sender::company().await?;
        let subject = format!("{} got your message", sender.name);
        let text = "Thank you for writing to us. We answer on the page below, and email you when we do.\n\n\
            If you didn't write to us, someone typed your address by mistake, and you don't have to do anything.";

        Self::about(sender, conversation, subject, text)
    }

    pub async fn answer(conversation: &Conversation, text: &str) -> laravel::Result<Self> {
        Self::about(
            Sender::company().await?,
            conversation,
            format!("Re: {} [{}]", conversation.subject, conversation.reference),
            text,
        )
    }

    fn about(sender: Sender, conversation: &Conversation, subject: String, text: &str) -> laravel::Result<Self> {
        Ok(Self {
            subject,
            paragraphs: paragraphs(text),
            reference: conversation.reference.clone(),
            url: url::temporary_signed_route(
                public::conversation_links::show,
                (24 * CONVERSATION_LINK_DAYS).hours(),
                (&sender.label, conversation.id),
            )?,
            sender,
        })
    }
}

impl Mailable for ConversationMail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            self.subject.clone(),
            "mail.conversation",
            data! {
                subject => self.subject,
                paragraphs => self.paragraphs,
                url => self.url,
                days => CONVERSATION_LINK_DAYS,
                later_url => format!("{}/conversation", tenancy::company_url(&self.sender.label)),
                reference => self.reference,
            },
        ))
    }
}

/// Tells the old address of a lead guest that the booking has a new one.
pub struct AddressChanged {
    sender: Sender,
    reference: String,
}

impl AddressChanged {
    pub async fn new(reference: &str) -> laravel::Result<Self> {
        Ok(Self {
            sender: Sender::company().await?,
            reference: reference.to_owned(),
        })
    }
}

impl Mailable for AddressChanged {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("Booking {} has a new email address", self.reference),
            "mail.address-changed",
            data! { reference => self.reference },
        ))
    }
}

/// Tells someone on a waiting list that they can book.
pub struct SeatsFree {
    sender: Sender,
    trip: String,
    leaves: String,
    guests: i32,
    pub url: String,
    later_url: String,
}

impl SeatsFree {
    /// Needs the package.
    pub async fn on(departure: &Departure, guests: i32) -> laravel::Result<Self> {
        let sender = Sender::company().await?;
        let site = tenancy::company_url(&sender.label);

        Ok(Self {
            trip: departure.tour_package.title.clone(),
            leaves: leaves(departure)?,
            guests,
            url: format!("{site}/book/{}", departure.id),
            later_url: format!("{site}/waiting-list/{}", departure.id),
            sender,
        })
    }
}

impl Mailable for SeatsFree {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("Seats are free for {}", self.trip),
            "mail.seats-free",
            data! {
                trip => self.trip,
                leaves => self.leaves,
                guests => self.guests,
                url => self.url,
                later_url => self.later_url,
            },
        ))
    }
}

/// Tells someone who asked that a trip has a date now.
pub struct DatesSet {
    sender: Sender,
    trip: String,
    /// Each with the day on which booking opens, if that is still to come.
    dates: Vec<(String, Option<String>)>,
    more: usize,
    pub url: String,
}

impl DatesSet {
    /// Needs the package of each date.
    pub async fn of(package: &TourPackage, departures: &[Departure]) -> laravel::Result<Self> {
        let sender = Sender::company().await?;
        let mut dates = Vec::new();

        for departure in departures.iter().take(DATES_IN_EMAIL) {
            dates.push((leaves(departure)?, departure.opens_on()?.map(long_day)));
        }

        Ok(Self {
            trip: package.title.clone(),
            more: departures.len() - dates.len(),
            dates,
            url: format!(
                "{}{}#dates",
                tenancy::company_url(&sender.label),
                public::tours::path(package)
            ),
            sender,
        })
    }
}

impl Mailable for DatesSet {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("{} has a date", self.trip),
            "mail.dates-set",
            data! { trip => self.trip, dates => self.dates, more => self.more, url => self.url },
        ))
    }
}

/// What the buyer of a gift voucher reads: how to pay for it, and then the voucher itself.
pub struct GiftVoucherMail {
    sender: Sender,
    pub subject: String,
    paragraphs: Vec<String>,
    facts: Vec<(&'static str, String)>,
    button: &'static str,
    /// Nothing when there is nothing left to open.
    pub url: Option<String>,
}

impl GiftVoucherMail {
    pub async fn to_pay(voucher: &GiftVoucher) -> laravel::Result<Self> {
        let text = "Thank you for your order! Pay for the voucher on the page below. As soon as we have the money, we \
            email you the voucher with its code.\n\nIf you didn't order one, someone typed your address by mistake, and \
            you don't have to do anything.";

        Self::about(
            voucher,
            "Pay for your gift voucher".to_owned(),
            text,
            "Pay for the voucher",
        )
        .await
    }

    pub async fn refused(voucher: &GiftVoucher, reason: &str) -> laravel::Result<Self> {
        let text = format!(
            "You told us that you paid for a gift voucher, and we couldn't find the money.\n\n{reason}\n\nYou can send \
             the receipt again, or pay another way."
        );

        Self::about(
            voucher,
            "We couldn't find your payment for the gift voucher".to_owned(),
            &text,
            "Try again",
        )
        .await
    }

    pub async fn ready(voucher: &GiftVoucher) -> laravel::Result<Self> {
        let sender = Sender::company().await?;
        let text = format!(
            "Thank you! Forward this email to whoever it is for, or open the voucher to print it.\n\nThey book a trip at \
             {} and type the code where they pay. The voucher never expires. What a trip doesn't use stays on it for the \
             next one.\n\nThe code is like cash, so share it only with them.",
            tenancy::company_url(&sender.label)
        );
        let subject = format!("Your gift voucher from {}", sender.name);
        let mut email = Self::about(voucher, subject, &text, "Open the voucher").await?;
        email.facts.push(("Code", voucher.written_code()));

        Ok(email)
    }

    pub async fn returned(voucher: &GiftVoucher) -> laravel::Result<Self> {
        let text = format!(
            "We sent {} back to you by {}. Your bank can need a few days to show it. The voucher doesn't work any more.",
            pesos(voucher.amount_centavos),
            voucher.returned_way.as_deref().unwrap_or_default()
        );
        let mut email = Self::about(voucher, "Your money back for the gift voucher".to_owned(), &text, "").await?;
        email.url = None;

        Ok(email)
    }

    async fn about(voucher: &GiftVoucher, subject: String, text: &str, button: &'static str) -> laravel::Result<Self> {
        let mut facts = vec![
            ("Gift voucher", voucher.reference.clone()),
            ("Worth", pesos(voucher.amount_centavos)),
        ];

        if let Some(name) = &voucher.for_name {
            facts.push(("For", name.clone()));
        }

        Ok(Self {
            sender: Sender::company().await?,
            subject,
            paragraphs: paragraphs(text),
            facts,
            button,
            url: Some(gift_vouchers::link(voucher).await?),
        })
    }
}

impl Mailable for GiftVoucherMail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            self.subject.clone(),
            "mail.gift-voucher",
            data! {
                subject => self.subject,
                paragraphs => self.paragraphs,
                facts => self.facts,
                button => self.button,
                url => self.url,
            },
        ))
    }
}

/// Asks the owner of an address whether they want the news. Nobody gets any before they say yes.
pub struct ConfirmNews {
    sender: Sender,
    pub url: String,
}

impl ConfirmNews {
    pub async fn to(subscriber: &Subscriber) -> laravel::Result<Self> {
        let sender = Sender::company().await?;

        Ok(Self {
            url: url::signed_route(public::my_news::show, (&sender.label, subscriber.id))?,
            sender,
        })
    }
}

impl Mailable for ConfirmNews {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("Do you want news from {}?", self.sender.name),
            "mail.confirm-news",
            data! { url => self.url },
        ))
    }
}

/// The company's news, for one person who asked for it.
pub struct News {
    sender: Sender,
    pub subject: String,
    paragraphs: Vec<String>,
    trips: Vec<Value>,
    address: Option<String>,
    /// Where this person stops the news, and where their email program does. Nothing in a test.
    pub stop_urls: Option<(String, String)>,
}

impl News {
    pub async fn of(
        newsletter: &Newsletter,
        packages: &[TourPackage],
        subscriber: Option<&Subscriber>,
    ) -> laravel::Result<Self> {
        let sender = Sender::company().await?;
        let site = tenancy::company_url(&sender.label);

        Ok(Self {
            subject: newsletter.subject.clone(),
            paragraphs: paragraphs(&newsletter.body),
            trips: packages
                .iter()
                .map(|package| {
                    json!({
                        "title": package.title,
                        "summary": package.summary,
                        "url": format!("{site}{}", public::tours::path(package)),
                        "price": pesos(package.base_price_centavos),
                    })
                })
                .collect(),
            address: tenancy::company()
                .await?
                .address
                .map(|address| address.replace('\n', ", ")),
            stop_urls: match subscriber {
                Some(subscriber) => {
                    let to = (&sender.label, subscriber.id);

                    Some((
                        url::signed_route(public::my_news::show, to)?,
                        url::signed_route(public::news_stops::store, to)?,
                    ))
                }
                None => None,
            },
            sender,
        })
    }
}

impl Mailable for News {
    fn build(&self) -> laravel::Result<Message> {
        let message = self.sender.message(
            self.subject.clone(),
            "mail.news",
            data! {
                subject => self.subject,
                paragraphs => self.paragraphs,
                trips => self.trips,
                address => self.address,
                stop_url => self.stop_urls.as_ref().map(|(page, _)| page),
            },
        );

        // Gmail and others show a button for these, which works without opening our site...
        Ok(match &self.stop_urls {
            Some((_, button)) => message
                .header("List-Unsubscribe", format!("<{button}>"))
                .header("List-Unsubscribe-Post", "List-Unsubscribe=One-Click"),
            None => message,
        })
    }
}

/// Something the office has to do, with a link to each thing.
pub struct StaffAlert {
    sender: Sender,
    pub subject: String,
    paragraphs: Vec<String>,
    /// What each one is, and the page to open.
    items: Vec<(String, String)>,
}

impl StaffAlert {
    /// Each item has the path of its page.
    pub async fn about(subject: &str, text: &str, items: &[(String, String)]) -> laravel::Result<Self> {
        Ok(Self::from(Sender::company().await?, subject, text, items))
    }

    /// The same for the Tourkada team, about its own site.
    pub fn for_team(subject: &str, text: &str, items: &[(String, String)]) -> Self {
        Self::from(Sender::team(), subject, text, items)
    }

    fn from(sender: Sender, subject: &str, text: &str, items: &[(String, String)]) -> Self {
        let site = tenancy::company_url(&sender.label);

        Self {
            subject: subject.to_owned(),
            paragraphs: paragraphs(text),
            items: items
                .iter()
                .map(|(text, path)| (text.clone(), format!("{site}{path}")))
                .collect(),
            sender,
        }
    }
}

impl Mailable for StaffAlert {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            self.subject.clone(),
            "mail.staff-alert",
            data! { subject => self.subject, paragraphs => self.paragraphs, items => self.items },
        ))
    }
}

/// Shows an Admin that their company's own email service works.
pub struct EmailTest {
    alert: StaffAlert,
    recipient: Address,
}

impl EmailTest {
    pub async fn to(user: &User, address: &str) -> laravel::Result<Self> {
        Ok(Self {
            alert: StaffAlert::about(
                "Your email service works",
                &format!("This email came through your own email service, from {address}. Is that right? Say so on this page, and guests get their emails from there too."),
                &[("Your email service".to_owned(), "/settings/email".to_owned())],
            )
            .await?,
            recipient: user.into(),
        })
    }
}

impl Mailable for EmailTest {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.alert.build()?.to(self.recipient.clone()))
    }
}

fn leaves(departure: &Departure) -> laravel::Result<String> {
    Ok(format!(
        "{}, {} {}",
        long_day(departure.departs_on),
        clock(&departure.departure_time)?,
        time_zones::name(&departure.time_zone)
    ))
}

/// Where and when the guests wait, such as "Alona Beach, Tuesday, January 5, 2027, 7:15 AM Philippine time".
fn waits(pickup: &Pickup, departure: &Departure) -> laravel::Result<String> {
    Ok(match (pickup.day, &pickup.time) {
        (Some(day), Some(time)) => format!(
            "{}, {}, {} {}",
            pickup.place,
            long_day(day),
            clock(time)?,
            time_zones::name(&departure.time_zone)
        ),
        _ => format!("{}. We'll tell you the time.", pickup.place),
    })
}

/// A moment as an email shows it, such as "Tuesday, January 5, 2027, 8:00 AM Philippine time".
pub fn long_moment(moment: Timestamp) -> laravel::Result<String> {
    Ok(moment
        .in_tz(philippine_time::TIME_ZONE)?
        .strftime("%A, %B %-d, %Y, %-I:%M %p Philippine time")
        .to_string())
}

/// A day as an email shows it, such as "Tuesday, January 5, 2027".
pub fn long_day(day: Date) -> String {
    day.strftime("%A, %B %-d, %Y").to_string()
}

fn clock(time: &str) -> laravel::Result<String> {
    Ok(Time::strptime("%H:%M", time)?.strftime("%-I:%M %p").to_string())
}

pub fn pesos(centavos: i64) -> String {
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
