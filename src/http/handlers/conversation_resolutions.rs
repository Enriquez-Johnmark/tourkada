use laravel::prelude::*;

use crate::actions::conversations;
use crate::models::{Conversation, User};

pub async fn store(Authenticated(actor): Authenticated<User>, conversation: Conversation) -> laravel::Result<Redirect> {
    conversations::resolve(&actor, conversation.id).await?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    conversation: Conversation,
) -> laravel::Result<Redirect> {
    conversations::reopen(&actor, conversation.id).await?;

    Ok(Redirect::back())
}
