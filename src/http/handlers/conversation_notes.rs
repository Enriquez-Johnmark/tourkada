use laravel::prelude::*;

use crate::actions::conversations;
use crate::models::{Conversation, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct NoteForm {
    #[validate(required, max_length(5000), label = "note")]
    text: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    conversation: Conversation,
    Valid(form): Valid<NoteForm>,
) -> laravel::Result<Redirect> {
    conversations::note(&actor, conversation.id, &form.text).await?;

    Ok(Redirect::back())
}
