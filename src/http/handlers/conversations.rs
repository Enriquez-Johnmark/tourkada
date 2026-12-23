use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::actions::conversations;
use crate::models::{Booking, Conversation, ConversationStatus, Guest, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Show {
    #[default]
    Open,
    /// Open, and this person looks after it.
    Mine,
    Resolved,
}

#[laravel::query]
pub struct ConversationFilters {
    #[default]
    show: Show,
    #[default]
    search: String,
}

/// What customers wrote. Whoever waits for an answer comes first, and the longest wait before the others.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ConversationFilters>,
) -> laravel::Result<Page> {
    conversations::arrive().await?;
    let search = filters.search.trim();
    let mut query = Conversation::query().with(Conversation::assignee);

    query = match filters.show {
        Show::Open => query.filter(Conversation::status.eq(ConversationStatus::Open)),
        Show::Mine => query
            .filter(Conversation::status.eq(ConversationStatus::Open) & Conversation::assigned_to.eq(Some(user.id))),
        Show::Resolved => query.filter(Conversation::status.eq(ConversationStatus::Resolved)),
    };

    if !search.is_empty() {
        query = query.filter(db::Condition::from(db::raw!(
            "strpos(lower(concat_ws(' ', reference, name, email, subject, booking_reference)), lower({search})) > 0"
        )));
    }

    let conversations = query
        .order_by(Conversation::is_waiting.desc())
        .order_by(db::raw!("CASE WHEN is_waiting THEN last_message_at END").asc())
        .order_by(Conversation::last_message_at.desc())
        .order_by(Conversation::id.desc())
        .paginate(25)
        .await?
        .with_query_string()
        .map(|conversation| {
            json!({
                "id": conversation.id,
                "reference": conversation.reference,
                "name": conversation.name,
                "subject": conversation.subject,
                "is_waiting": conversation.is_waiting,
                "assignee": conversation.assignee.as_ref().map(|user| &user.name),
                "last_message_at": conversation.last_message_at,
            })
        });

    Ok(inertia::render(
        "messages/Index",
        props! {
            "conversations" => conversations,
            "show" => filters.show,
            "search" => search,
        },
    ))
}

pub async fn show(mut conversation: Conversation) -> laravel::Result<Page> {
    conversations::arrive().await?;
    conversation
        .load((Conversation::messages, Conversation::assignee))
        .await?;
    let booking = match &conversation.booking_reference {
        Some(reference) => {
            Booking::query()
                .with(Booking::guests)
                .filter(Booking::reference.eq(reference))
                .first()
                .await?
        }
        None => None,
    };
    let mut messages: Vec<_> = conversation.messages.iter().collect();
    messages.sort_by_key(|message| message.id);
    let messages: Vec<_> = messages
        .into_iter()
        .map(|message| {
            json!({
                "id": message.id,
                "kind": message.kind,
                "body": message.body,
                "author": message.author_name,
                "email_status": message.email_status,
                "created_at": message.created_at,
            })
        })
        .collect();
    let people: Vec<_> = conversations::people()
        .await?
        .iter()
        .map(|person| json!({ "id": person.id, "name": person.name }))
        .collect();

    Ok(inertia::render(
        "messages/Show",
        props! {
            "conversation" => json!({
                "id": conversation.id,
                "reference": conversation.reference,
                "name": conversation.name,
                "email": conversation.email,
                "subject": conversation.subject,
                "booking_reference": conversation.booking_reference,
                "is_trip_request": conversation.trip_request.is_some(),
                "status": conversation.status,
                "is_waiting": conversation.is_waiting,
                "assignee": conversation.assignee.as_ref().map(|user| json!({ "id": user.id, "name": user.name })),
                "created_at": conversation.created_at,
            }),
            "booking" => booking.map(|booking| json!({
                "id": booking.id,
                "lead_guest": booking.guests.iter().find(|guest| guest.is_lead).and_then(Guest::name),
                // Anyone can type a reference, so the page says whether the address fits...
                "is_theirs": booking.guests.iter().any(|guest| {
                    guest.email.as_ref().is_some_and(|email| email.eq_ignore_ascii_case(&conversation.email))
                }),
            })),
            "messages" => messages,
            "people" => people,
        },
    ))
}
