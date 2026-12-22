use laravel::inertia;
use laravel::prelude::*;

use crate::actions::conversations;
use crate::models::ConversationMessage;

pub async fn store(message: ConversationMessage) -> laravel::Result<Redirect> {
    conversations::retry(&message).await?;
    inertia::flash("toast", "Trying to send the email again.")?;

    Ok(Redirect::back())
}
