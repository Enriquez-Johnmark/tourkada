use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{GuestEmailStatus, User};
use crate::readable_code;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ConversationStatus {
    #[default]
    Open,
    Resolved,
}

/// A trip that a group wants for itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TripRequest {
    /// Empty when they want something that isn't on the site.
    pub tour_package_id: Option<u64>,
    pub day: Option<Date>,
    pub guests: i32,
}

/// A customer's question and everything written about it since.
#[model]
pub struct Conversation {
    pub id: u64,
    pub reference: String,
    pub name: String,
    pub email: String,
    pub subject: String,
    /// As the customer typed it, so it may name no booking.
    pub booking_reference: Option<String>,
    /// Set when they asked for a private trip.
    pub trip_request: Option<Json<TripRequest>>,
    #[default]
    pub status: ConversationStatus,
    /// The customer wrote last, so someone has to answer.
    #[default]
    pub is_waiting: bool,
    pub assigned_to: Option<u64>,
    pub last_message_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "assigned_to")]
    pub assignee: BelongsTo<Option<User>>,
    #[has_many]
    pub messages: HasMany<ConversationMessage>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    Customer,
    Answer,
    /// Only for staff.
    Note,
}

#[model]
pub struct ConversationMessage {
    pub id: u64,
    pub conversation_id: u64,
    pub kind: MessageKind,
    pub body: String,
    pub author_id: Option<u64>,
    pub author_name: Option<String>,
    /// Only an answer has one. `Skipped` means the customer read it on the site.
    pub email_status: Option<GuestEmailStatus>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub conversation: BelongsTo<Conversation>,
}

#[factory(Conversation)]
pub struct ConversationFactory;

impl ConversationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Conversation> {
        create!(Conversation {
            reference: readable_code::generate(8),
            name: fake.name(),
            email: fake.unique().email(),
            subject: "Can we bring a dog?",
            last_message_at: laravel::now(),
        })
    }
}

#[factory(ConversationMessage)]
pub struct ConversationMessageFactory;

impl ConversationMessageFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<ConversationMessage> {
        create!(ConversationMessage {
            conversation: Conversation::factory(),
            kind: MessageKind::Answer,
            body: "Yes, on a leash.",
            author_name: "Marco Manager",
            email_status: GuestEmailStatus::Failed,
        })
    }
}
