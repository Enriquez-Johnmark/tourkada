use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{self, atomically, audit};
use crate::http::handlers::departures;
use crate::models::{AuditAction, Departure, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct GroupChatForm {
    #[validate(
        url("https").message("Paste the whole link of the group, with https:// at the start."),
        max_length(500),
        label = "link"
    )]
    group_chat_url: Option<String>,
}

/// The link of the group in which the guests of one date talk to each other.
pub async fn update(
    Authenticated(actor): Authenticated<User>,
    departure: Departure,
    Valid(form): Valid<GroupChatForm>,
) -> laravel::Result<Redirect> {
    atomically(async || {
        let mut departure = actions::departures::lock(departure.id).await?;

        if departure.status.is_final() {
            invalid!(status => format!("This departure is {}, so it can't be changed.", departure.status.word()));
        }

        let before = departure.group_chat_url.clone();

        if before == form.group_chat_url {
            return Ok(());
        }

        update!(departure {
            group_chat_url: form.group_chat_url.clone()
        })
        .await?;

        audit::changed(
            Some(&actor),
            AuditAction::DepartureUpdated,
            &departure,
            Some(json!({ "group_chat_url": before })),
            json!({ "group_chat_url": form.group_chat_url }),
        )
        .await
    })
    .await?;
    inertia::flash(
        "toast",
        if form.group_chat_url.is_some() {
            "Link saved. Confirmed guests see it from now on."
        } else {
            "Guests don't see a group chat any more."
        },
    )?;

    Ok(redirect!(departures::edit, &departure))
}
