use laravel::mail::{self, Address};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use laravel::{cache, db};
use serde_json::json;

use crate::actions::audit;
use crate::jobs::{AlertOffice, SendAnswer};
use crate::mail::{ConversationMail, StaffAlert};
use crate::models::{
    AuditAction, Conversation, ConversationMessage, ConversationStatus, GuestEmailStatus, MessageKind, Role,
    TripRequest, User,
};
use crate::{readable_code, tenancy};

/// How long an answer waits before it is emailed, in case the customer is reading along on the site.
const EMAIL_AFTER_MINUTES: i64 = 1;

/// How long people who have Messages open get to answer before we email them.
const REMIND_AFTER_MINUTES: i64 = 5;

/// An open Messages page says so every few seconds, so someone who leaves is gone within this time.
const HERE_SECONDS: i64 = 45;

pub struct NewConversation {
    pub name: String,
    pub email: String,
    pub subject: String,
    pub booking_reference: Option<String>,
    pub trip_request: Option<TripRequest>,
    pub text: String,
}

/// Keep a customer's question, and tell them and the company that it arrived.
pub async fn start(new: NewConversation) -> laravel::Result<Conversation> {
    db::transaction(async |_| {
        let conversation = create!(Conversation {
            reference: readable_code::generate(8),
            name: new.name,
            email: new.email,
            subject: new.subject,
            booking_reference: new.booking_reference,
            trip_request: new.trip_request,
            last_message_at: laravel::now(),
        })
        .await?;
        let message = add(None, &conversation, MessageKind::Customer, &new.text).await?;
        audit::changed(None, AuditAction::ConversationStarted, &conversation, None, json!({})).await?;

        // Anyone can type any address, so this email repeats nothing that they wrote...
        mail::to(conversation.email.as_str())
            .queue(ConversationMail::received(&conversation).await?)
            .await?;
        tell_office(&message).await?;

        Ok(conversation)
    })
    .await
}

/// The customer writes again, which opens a resolved conversation too.
pub async fn write_back(id: u64, text: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut conversation = lock(id).await?;
        let message = add(None, &conversation, MessageKind::Customer, text).await?;

        if conversation.status == ConversationStatus::Resolved {
            audit::changed(None, AuditAction::ConversationReopened, &conversation, None, json!({})).await?;
        }

        let was_waiting = conversation.is_waiting;
        update!(conversation {
            status: ConversationStatus::Open,
            is_waiting: true,
            last_message_at: laravel::now(),
        })
        .await?;

        // Several messages in a row need only one email...
        if !was_waiting {
            tell_office(&message).await?;
        }

        Ok(())
    })
    .await
}

/// Answer the customer. Whoever answers first takes the conversation.
pub async fn answer(actor: &User, id: u64, text: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut conversation = lock(id).await?;
        refuse_resolved(&conversation)?;
        let message = add(Some(actor), &conversation, MessageKind::Answer, text).await?;
        update!(conversation {
            is_waiting: false,
            // Someone from Tourkada who only visits doesn't stay to look after it...
            assigned_to: conversation
                .assigned_to
                .or((actor.role != Role::Support).then_some(actor.id)),
            last_message_at: laravel::now(),
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::ConversationAnswered,
            &conversation,
            None,
            json!({}),
        )
        .await?;

        send(&message).await
    })
    .await
}

/// Write something for staff only.
pub async fn note(actor: &User, id: u64, text: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let conversation = lock(id).await?;
        add(Some(actor), &conversation, MessageKind::Note, text).await?;

        audit::changed(
            Some(actor),
            AuditAction::ConversationNoted,
            &conversation,
            None,
            json!({}),
        )
        .await
    })
    .await
}

pub async fn assign(actor: &User, id: u64, user_id: Option<u64>) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut conversation = lock(id).await?;
        let person = match user_id {
            Some(id) => match people().await?.into_iter().find(|person| person.id == id) {
                Some(person) => Some(person),
                None => invalid!(user_id => "Choose someone who can answer messages."),
            },
            None => None,
        };
        update!(conversation {
            assigned_to: person.as_ref().map(|person| person.id)
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::ConversationAssigned,
            &conversation,
            None,
            json!({ "assigned_to": person.map(|person| person.name) }),
        )
        .await
    })
    .await
}

pub async fn resolve(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut conversation = lock(id).await?;
        refuse_resolved(&conversation)?;
        update!(conversation {
            status: ConversationStatus::Resolved,
            is_waiting: false
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::ConversationResolved,
            &conversation,
            None,
            json!({}),
        )
        .await
    })
    .await
}

pub async fn reopen(actor: &User, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut conversation = lock(id).await?;

        if conversation.status == ConversationStatus::Open {
            invalid!(status => "This conversation is open already.");
        }

        update!(conversation {
            status: ConversationStatus::Open
        })
        .await?;

        audit::changed(
            Some(actor),
            AuditAction::ConversationReopened,
            &conversation,
            None,
            json!({}),
        )
        .await
    })
    .await
}

/// Remove a conversation and everything written in it, notes too.
pub async fn delete(actor: Option<&User>, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let conversation = lock(id).await?;
        conversation.clone().delete().await?;

        audit::changed(actor, AuditAction::ConversationDeleted, &conversation, None, json!({})).await
    })
    .await
}

/// Try an answer that wasn't delivered again.
pub async fn retry(message: &ConversationMessage) -> laravel::Result<()> {
    if message.email_status != Some(GuestEmailStatus::Failed) {
        invalid!(status => "This email doesn't need another try.");
    }

    mark(message.id, GuestEmailStatus::Queued).await?;

    send(message).await
}

/// Everyone at the company who can look after a conversation.
pub async fn people() -> laravel::Result<Vec<User>> {
    let mut people = User::query()
        .filter(User::role.is_in([Role::Admin, Role::Manager]))
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .get()
        .await?;
    people.retain(User::is_active);

    Ok(people)
}

/// How many customers wait for an answer.
pub async fn waiting() -> laravel::Result<u64> {
    Conversation::query()
        .filter(Conversation::is_waiting.eq(true))
        .count()
        .await
}

/// Remember that someone at the company has Messages open.
pub async fn arrive() -> laravel::Result<()> {
    cache::put(&here_key().await?, &true, HERE_SECONDS.seconds()).await
}

/// Whether a customer who writes now is likely to get an answer at once.
pub async fn office_is_here() -> laravel::Result<bool> {
    Ok(cache::get(&here_key().await?).await?.unwrap_or(false))
}

async fn here_key() -> laravel::Result<String> {
    Ok(format!("office-here:{}", tenancy::company().await?.id))
}

/// What to email about an answer, or `None` when the customer has read it on the site.
pub async fn prepare(message_id: u64) -> laravel::Result<Option<(Address, ConversationMail)>> {
    let message = ConversationMessage::query()
        .with(ConversationMessage::conversation)
        .filter(ConversationMessage::id.eq(message_id) & ConversationMessage::email_status.eq(GuestEmailStatus::Queued))
        .first()
        .await?;
    let Some(message) = message else {
        return Ok(None);
    };
    let conversation = &message.conversation;

    if seen_at(conversation.id)
        .await?
        .is_some_and(|seen| seen > message.created_at)
    {
        mark(message.id, GuestEmailStatus::Skipped).await?;

        return Ok(None);
    }

    Ok(Some((
        Address::new(&conversation.email).with_name(&conversation.name),
        ConversationMail::answer(conversation, &message.body).await?,
    )))
}

pub async fn mark(message_id: u64, status: GuestEmailStatus) -> laravel::Result<()> {
    let Some(mut message) = ConversationMessage::find(message_id).await? else {
        return Ok(());
    };

    update!(message { email_status: status }).await
}

/// Remember that the customer has the conversation in front of them.
pub async fn see(id: u64) -> laravel::Result<()> {
    cache::put(&seen_key(id), &laravel::now().timestamp(), 10.minutes()).await
}

async fn seen_at(id: u64) -> laravel::Result<Option<Timestamp>> {
    cache::get(&seen_key(id)).await
}

fn seen_key(id: u64) -> String {
    format!("conversation-seen:{id}")
}

async fn add(
    author: Option<&User>,
    conversation: &Conversation,
    kind: MessageKind,
    text: &str,
) -> laravel::Result<ConversationMessage> {
    create!(ConversationMessage {
        conversation_id: conversation.id,
        kind: kind,
        body: text,
        author_id: author.map(|author| author.id),
        author_name: author.map(|author| author.name.clone()),
        email_status: (kind == MessageKind::Answer).then_some(GuestEmailStatus::Queued),
    })
    .await
}

async fn send(message: &ConversationMessage) -> laravel::Result<()> {
    SendAnswer {
        company_id: tenancy::company().await?.id,
        message_id: message.id,
    }
    .dispatch()
    .delay(EMAIL_AFTER_MINUTES.minutes())
    .await?;

    Ok(())
}

/// Email the office about a customer's message, or give whoever has Messages open a few minutes to answer first.
async fn tell_office(message: &ConversationMessage) -> laravel::Result<()> {
    let delay = if office_is_here().await? {
        REMIND_AFTER_MINUTES
    } else {
        0
    };
    AlertOffice {
        company_id: tenancy::company().await?.id,
        message_id: message.id,
    }
    .dispatch()
    .delay(delay.minutes())
    .await?;

    Ok(())
}

/// Who to email about a customer's message, and what. `None` when someone has dealt with it already.
pub async fn prepare_alert(message_id: u64) -> laravel::Result<Option<(String, StaffAlert)>> {
    let message = ConversationMessage::query()
        .with(ConversationMessage::conversation)
        .filter(ConversationMessage::id.eq(message_id))
        .first()
        .await?;
    let Some(message) = message else {
        return Ok(None);
    };
    let conversation = &message.conversation;
    let is_answered = ConversationMessage::query()
        .filter(
            ConversationMessage::conversation_id.eq(conversation.id)
                & ConversationMessage::kind.eq(MessageKind::Answer)
                & ConversationMessage::id.gt(message.id),
        )
        .exists()
        .await?;

    if is_answered || !conversation.is_waiting {
        return Ok(None);
    }

    let assignee = match conversation.assigned_to {
        Some(id) => User::find(id).await?.filter(User::is_active),
        None => None,
    };
    let address = match assignee {
        Some(user) => Some(user.email),
        None => tenancy::company().await?.contact_email,
    };
    let Some(address) = address else {
        return Ok(None);
    };
    let item = (
        format!("{}: {}", conversation.reference, conversation.subject),
        format!("/messages/{}", conversation.id),
    );
    let alert = StaffAlert::about(
        "A customer waits for an answer",
        "Answer on the page below. An answer to this email doesn't reach the customer.",
        &[item],
    )
    .await?;

    Ok(Some((address, alert)))
}

fn refuse_resolved(conversation: &Conversation) -> laravel::Result<()> {
    if conversation.status == ConversationStatus::Resolved {
        invalid!(status => "This conversation is resolved. Reopen it first.");
    }

    Ok(())
}

async fn lock(id: u64) -> laravel::Result<Conversation> {
    Conversation::query()
        .filter(Conversation::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}
