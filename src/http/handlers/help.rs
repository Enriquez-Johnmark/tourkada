use laravel::head;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::help::{self, Topic};
use crate::models::User;

pub async fn index(Authenticated(user): Authenticated<User>) -> Page {
    let topics: Vec<&Topic> = help::topics_for(user.role).collect();

    inertia::render("help/Index", props! { "topics" => topics })
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(topic): Params<String>) -> laravel::Result<Page> {
    let topic = help::topics_for(user.role)
        .find(|known| known.slug == topic)
        .or_abort(404)?;
    head::merge(head::Head::new().title(topic.title));

    Ok(inertia::render(
        "help/Show",
        props! { "topic" => topic, "text" => topic.text },
    ))
}
