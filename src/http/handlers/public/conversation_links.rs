use laravel::prelude::*;

use crate::http::handlers::public::conversations;
use crate::models::Conversation;

/// The link in an email about a conversation. Only that email has it, so whoever opens it can read the address.
pub async fn show(session: Session, Params((_, id)): Params<(String, u64)>) -> laravel::Result<Redirect> {
    let conversation = Conversation::find(id).await?.or_abort(404)?;
    conversations::open(&session, conversation.id)?;

    // Without the signature in the address, a copied link opens nothing...
    Ok(redirect!(conversations::show))
}
