use laravel::prelude::*;

use crate::actions::conversations;
use crate::models::{Conversation, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct AnswerForm {
    #[validate(required, max_length(5000), label = "answer")]
    text: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    conversation: Conversation,
    Valid(form): Valid<AnswerForm>,
) -> laravel::Result<Redirect> {
    conversations::answer(&actor, conversation.id, &form.text).await?;

    Ok(Redirect::back())
}
