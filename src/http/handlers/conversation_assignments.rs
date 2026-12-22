use laravel::prelude::*;

use crate::actions::conversations;
use crate::models::{Conversation, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct AssignmentForm {
    /// Nobody looks after it when this is empty.
    user_id: Option<u64>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    conversation: Conversation,
    Valid(form): Valid<AssignmentForm>,
) -> laravel::Result<Redirect> {
    conversations::assign(&actor, conversation.id, form.user_id).await?;

    Ok(Redirect::back())
}
