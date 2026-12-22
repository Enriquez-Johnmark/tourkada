use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::bookings::philippine_moment;
use crate::models::{PortalPolicy, Post, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct PublicationForm {
    /// In Philippine time. Empty means now.
    #[validate(date_format("%Y-%m-%dT%H:%M"), label = "time")]
    publish_at: Option<String>,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    post: Post,
    Valid(form): Valid<PublicationForm>,
) -> laravel::Result<Redirect> {
    let at = form.publish_at.as_deref().map(philippine_moment).transpose()?;
    actions::posts::publish(&actor, post.id, at).await?;
    inertia::flash(
        "toast",
        if at.is_some() {
            "Scheduled. It appears on the site by itself."
        } else {
            "The post is on the site."
        },
    )?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    actions::posts::unpublish(&actor, post.id).await?;
    inertia::flash("toast", "The post is a draft again.")?;

    Ok(Redirect::back())
}
