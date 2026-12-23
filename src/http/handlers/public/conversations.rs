use laravel::context;
use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::{ValidRequest, invalid};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::audit;
use crate::actions::conversations::{self, NewConversation};
use crate::connection;
use crate::http::handlers::public::my_bookings;
use crate::models::{Conversation, ConversationMessage, MessageKind};
use crate::tenancy;

/// The conversation this browser may read and write in.
const OPENED: &str = "conversation";

/// How long that lasts. After it, the link in the email or a new code opens it again.
const OPEN_HOURS: i64 = 12;

#[derive(Serialize, Deserialize)]
struct Opened {
    id: u64,
    until: Timestamp,
}

#[laravel::input]
#[validate(anyone)]
pub struct ContactForm {
    #[validate(required, max_length(150))]
    name: String,
    #[validate(required, email, max_length(255), label = "email address")]
    email: String,
    #[validate(required, max_length(150))]
    subject: String,
    #[validate(max_length(20))]
    booking_reference: Option<String>,
    #[validate(required, max_length(5000), label = "message")]
    text: String,
    /// Hidden from people, so only a program fills it in.
    website: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct MessageForm {
    #[validate(required, max_length(5000), label = "message")]
    text: String,
}

/// The form to write to the company.
pub async fn create(session: Session) -> laravel::Result<Page> {
    let booking = my_bookings::opened(&session).await?;
    let company = tenancy::company().await?;
    head::merge(
        Head::new()
            .title("Contact us")
            .description(format!(
                "Ask {} about a trip or a booking, by message, phone or email.",
                company.name
            ))
            .canonical()
            .og_type(OgType::Website),
    );

    Ok(inertia::render(
        "public/Contact",
        props! {
            "booking_reference" => booking.map(|booking| booking.reference),
            "has_conversation" => opened(&session).await?.is_some(),
        },
    ))
}

pub async fn store(session: Session, input: ValidRequest<ContactForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    if form.website.is_some() {
        invalid!(text => "We couldn't take this message. Call us and we'll help.");
    }

    start(
        &session,
        &request,
        NewConversation {
            name: form.name,
            email: form.email,
            subject: form.subject,
            booking_reference: form.booking_reference.map(|text| my_bookings::tidy(&text)),
            trip_request: None,
            text: form.text,
        },
    )
    .await
}

/// Keep what a customer wrote and open the conversation for them.
pub async fn start(session: &Session, request: &Request, new: NewConversation) -> laravel::Result<Redirect> {
    // The address gets an email each time, so nobody may fill a stranger's inbox through us...
    for (key, limit) in [
        (format!("contact:{}", connection::of(request)), Limit::per(5, 1.hour())),
        (
            format!("contact:{}:{}", tenancy::company().await?.id, new.email.to_lowercase()),
            Limit::per(5, 24.hours()),
        ),
    ] {
        if rate_limit::attempt(&key, limit).await?.is_err() {
            invalid!(text => "You sent several messages already. Write in your open conversation, or call us.");
        }
    }

    context::add_hidden(audit::CUSTOMER, true);
    let conversation = conversations::start(new).await?;
    open(session, conversation.id)?;
    // On a shared computer, the back button must not bring the filled-in form back...
    inertia::clear_history()?;
    inertia::flash("toast", "We got your message.")?;

    Ok(redirect!(show))
}

/// The conversation this browser has open, or the form to open one.
pub async fn show(session: Session) -> laravel::Result<Page> {
    let Some(conversation) = opened(&session).await? else {
        return Ok(inertia::render("public/FindConversation", props! {}));
    };
    // Notes are for staff only, so they never leave the database here...
    let messages = ConversationMessage::query()
        .filter(
            ConversationMessage::conversation_id.eq(conversation.id)
                & ConversationMessage::kind.is_in([MessageKind::Customer, MessageKind::Answer]),
        )
        .order_by(ConversationMessage::id.asc())
        .get()
        .await?;
    conversations::see(conversation.id).await?;

    Ok(inertia::render(
        "public/Conversation",
        props! {
            "reference" => &conversation.reference,
            "subject" => &conversation.subject,
            "email" => &conversation.email,
            "status" => conversation.status,
            "messages" => messages.iter().map(message).collect::<Vec<_>>(),
        },
    ))
}

pub async fn update(session: Session, Valid(form): Valid<MessageForm>) -> laravel::Result<Redirect> {
    let Some(conversation) = opened(&session).await? else {
        inertia::flash("toast", "Open your conversation again to go on.")?;

        return Ok(redirect!(show));
    };

    if rate_limit::attempt(&format!("conversation:{}", conversation.id), Limit::per(60, 1.hour()))
        .await?
        .is_err()
    {
        invalid!(text => "You sent a lot of messages. Wait a few minutes, or call us.");
    }

    context::add_hidden(audit::CUSTOMER, true);
    conversations::write_back(conversation.id, &form.text).await?;

    Ok(redirect!(show))
}

/// Forget the conversation, for someone on a shared computer.
pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    session.forget(OPENED);
    inertia::clear_history()?;

    Ok(redirect!(show))
}

/// Let this browser read and write in a conversation, because its owner sent it, or opened our email to them.
pub fn open(session: &Session, id: u64) -> laravel::Result<()> {
    session.regenerate()?;
    session.put(
        OPENED,
        Opened {
            id,
            until: laravel::now().timestamp() + OPEN_HOURS.hours(),
        },
    );

    Ok(())
}

async fn opened(session: &Session) -> laravel::Result<Option<Conversation>> {
    match session.get::<Opened>(OPENED) {
        Some(opened) if opened.until > laravel::now().timestamp() => Conversation::find(opened.id).await,
        _ => Ok(None),
    }
}

/// Customers hear from the company, so the person who wrote stays inside the office.
fn message(message: &ConversationMessage) -> Value {
    json!({
        "id": message.id,
        "kind": message.kind,
        "body": message.body,
        "created_at": message.created_at,
    })
}
