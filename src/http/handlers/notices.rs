use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{atomically, audit};
use crate::http::handlers::bookings::philippine_moment;
use crate::models::{AuditAction, Notice, PortalPolicy, User};

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_companies))]
pub struct NoticeForm {
    #[validate(required, max_length(500), label = "notice")]
    body: String,
    #[validate(required, label = "last moment")]
    shows_until: String,
}

pub async fn index() -> laravel::Result<Page> {
    let notices = Notice::query()
        .filter(Notice::is_shown())
        .order_by(Notice::shows_until.asc())
        .order_by(Notice::id.asc())
        .get()
        .await?;

    Ok(inertia::render("companies/Notices", props! { "shown" => notices }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<NoticeForm>,
) -> laravel::Result<Redirect> {
    let until = philippine_moment(&form.shows_until)?;

    if until <= laravel::now().timestamp() {
        invalid!(shows_until => "Choose a moment that is still to come.");
    }

    atomically(async || {
        let notice = create!(Notice {
            body: form.body,
            shows_until: until
        })
        .await?;

        audit::created(Some(&actor), AuditAction::NoticeAdded, &notice).await
    })
    .await?;
    inertia::flash("toast", "Everyone who signs in sees this notice now.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, notice: Notice) -> laravel::Result<Redirect> {
    atomically(async || {
        audit::deleted(&actor, AuditAction::NoticeRemoved, &notice).await?;

        notice.delete().await
    })
    .await?;
    inertia::flash("toast", "The notice is gone.")?;

    Ok(Redirect::back())
}
