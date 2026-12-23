use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::{email_accounts, one_time_codes};
use crate::connection;
use crate::http::handlers::public::{conversations, my_bookings};
use crate::mail::OneTimeCode;
use crate::models::Conversation;

/// The conversation that this browser asked a code for.
const ASKED: &str = "conversation_asked";

#[laravel::input]
#[validate(anyone)]
pub struct AskForm {
    #[validate(required, max_length(20))]
    reference: String,
    #[validate(required, email, max_length(255), label = "email address")]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct CodeForm {
    #[validate(required, max_length(20))]
    code: String,
}

/// Email a code to the address of a conversation. The answer is the same when nothing matches, so nobody learns who
/// wrote to the company.
pub async fn store(session: Session, input: ValidRequest<AskForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    if rate_limit::attempt(
        &format!("conversation-codes:{}", connection::of(&request)),
        Limit::per(10, 15.minutes()),
    )
    .await?
    .is_err()
    {
        invalid!(reference => "There were too many tries. Wait a while, or call us.");
    }

    session.forget(ASKED);
    let conversation = Conversation::query()
        .filter(Conversation::reference.eq(my_bookings::tidy(&form.reference)))
        .first()
        .await?
        .filter(|conversation| conversation.email.eq_ignore_ascii_case(&form.email));

    if let Some(conversation) = conversation {
        let code = one_time_codes::issue(&subject(&conversation), &conversation.email).await?;
        email_accounts::queue(
            conversation.email.as_str(),
            OneTimeCode::new(&format!("your conversation {}", conversation.reference), code).await?,
        )
        .await?;
        session.put(ASKED, conversation.id);
    }

    inertia::flash("code_sent", true)?;

    Ok(redirect!(conversations::show))
}

pub async fn update(session: Session, Valid(form): Valid<CodeForm>) -> laravel::Result<Redirect> {
    let asked = match session.get::<u64>(ASKED) {
        Some(id) => Conversation::find(id).await?,
        None => None,
    };
    let Some(conversation) = asked else {
        invalid!(code => one_time_codes::WRONG);
    };
    one_time_codes::redeem(&subject(&conversation), Some(&conversation.email), &form.code).await?;
    session.forget(ASKED);
    conversations::open(&session, conversation.id)?;

    Ok(redirect!(conversations::show))
}

fn subject(conversation: &Conversation) -> String {
    format!("conversation:{}", conversation.id)
}
