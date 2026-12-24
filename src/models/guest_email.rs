use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Booking, User};

/// Why a guest is written to. It decides which details and which button the email has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GuestEmailKind {
    /// They booked on the company's site, and it hasn't confirmed yet.
    Received,
    Confirmation,
    Reminder,
    ItineraryChange,
    /// The company asks to move to another date.
    DateChange,
    /// The date change was withdrawn.
    DateKept,
    /// The booking is on another date now.
    Moved,
    /// The trip was called off, so the guest chooses another date or a refund.
    DepartureCancelled,
    /// The booking was cancelled with a full refund.
    Refund,
    /// They, or some of their guests, don't come any more.
    Cancelled,
    /// The company has their money.
    PaymentAccepted,
    /// The company couldn't find their money.
    PaymentRefused,
    /// Everything has to be paid soon.
    BalanceDue,
    /// They are back, and the company tells them what comes now.
    AfterTrip,
    /// The trip is over, and other travellers would like to know how it was.
    ReviewRequest,
    /// Something a Manager wrote.
    Message,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GuestEmailStatus {
    #[default]
    Queued,
    Sent,
    /// Every try failed.
    Failed,
    /// It was no longer true when its turn came, such as a reminder for a booking that was cancelled.
    Skipped,
}

/// One email about a booking, written when it is queued and kept as the history of what guests were told.
#[model]
pub struct GuestEmail {
    pub id: u64,
    pub booking_id: u64,
    pub kind: GuestEmailKind,
    pub subject: String,
    /// Paragraphs, with an empty line between them.
    pub message: String,
    pub recipient: String,
    #[default]
    pub status: GuestEmailStatus,
    /// The database refuses a second email with the same key.
    #[serde(skip)]
    pub once_key: Option<String>,
    pub created_by: Option<u64>,
    pub sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub booking: BelongsTo<Booking>,
    #[belongs_to(foreign_key = "created_by")]
    pub author: BelongsTo<Option<User>>,
}

#[factory(GuestEmail)]
pub struct GuestEmailFactory;

impl GuestEmailFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<GuestEmail> {
        create!(GuestEmail {
            booking: Booking::factory(),
            kind: GuestEmailKind::Message,
            subject: "What to bring",
            message: "Bring a towel.",
            recipient: fake.unique().email(),
        })
    }

    pub fn failed(self) -> Self {
        self.state(|email, _| email.status(GuestEmailStatus::Failed))
    }
}
