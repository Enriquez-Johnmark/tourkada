use laravel::prelude::*;

use crate::actions::waiting_list;
use crate::http::handlers::guest_lists;
use crate::models::{User, WaitingListEntry};

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    waiting_list_entry: WaitingListEntry,
) -> laravel::Result<Redirect> {
    waiting_list::remove(&actor, waiting_list_entry.id).await?;

    Ok(redirect!(guest_lists::show, waiting_list_entry.departure_id))
}
