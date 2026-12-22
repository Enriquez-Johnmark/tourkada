use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, invalid};
use serde::{Deserialize, Serialize};

use crate::actions::{self, audit};
use crate::models::{AuditAction, PortalPolicy, Post, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Scheduled,
    Published,
}

#[laravel::query]
pub struct PostFilters {
    status: Option<PostStatus>,
    #[default]
    search: String,
}

#[laravel::input(fills = Post)]
#[validate(authorize(PortalPolicy::manage_packages), rules = Self::rules)]
pub struct PostForm {
    #[validate(required, max_length(150))]
    title: String,
    #[transform(lowercase)]
    #[validate(required, max_length(150), label = "web address")]
    slug: String,
    #[validate(max_length(320))]
    summary: Option<String>,
    #[validate(max_length(20_000), label = "text")]
    body: Option<String>,
    #[validate(max_length(60))]
    category: Option<String>,
    #[serde(default)]
    #[validate(max_items(10), each(required, max_length(40)))]
    tags: Vec<String>,
}

impl PostForm {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = if request.method() == "POST" {
            Rule::unique(Post::slug)
        } else {
            let post: Post = request.bound().await?;
            Rule::unique(Post::slug).ignore(post.id)
        };

        Ok(rules.field("slug", [unique.into(), Rule::regex("^[a-z0-9]+(-[a-z0-9]+)*$")?]))
    }
}

pub async fn index(Query(filters): Query<PostFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let now = laravel::now().timestamp();
    let mut query = match filters.status {
        None => Post::query(),
        Some(PostStatus::Draft) => Post::query().filter(Post::published_at.is_null()),
        Some(PostStatus::Scheduled) => Post::query().filter(Post::published_at.gt(now)),
        Some(PostStatus::Published) => Post::query().filter(Post::is_live()),
    };

    if !search.is_empty() {
        query = query.filter(Post::title.contains(search));
    }

    let posts = query.order_by(Post::id.desc()).paginate(20).await?.with_query_string();

    Ok(inertia::render(
        "posts/Index",
        props! { "posts" => posts, "status" => filters.status, "search" => search },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "posts/Create",
        props! { "categories" => categories().await? },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    let post = db::transaction(async |_| {
        let post = create!(Post { ..&form }).await?;
        audit::created(Some(&actor), AuditAction::PostCreated, &post).await?;

        Ok(post)
    })
    .await?;
    inertia::flash("toast", "Post saved as a draft.")?;

    Ok(redirect!(edit, &post))
}

pub async fn edit(post: Post) -> laravel::Result<Page> {
    let missing = post.missing_for_publication();
    let is_live = post.published_at.is_some_and(|at| at <= laravel::now().timestamp());

    Ok(inertia::render(
        "posts/Edit",
        props! {
            "post" => post,
            "missing" => missing,
            "categories" => categories().await?,
            "is_live" => is_live,
        },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    post: Post,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let before = actions::posts::lock(post.id).await?;
        let mut changed = before.clone();
        update!(changed { ..&form }).await?;
        let missing = changed.missing_for_publication();

        if changed.published_at.is_some() && !missing.is_empty() {
            invalid!(status => format!(
                "A published post needs {}. Take it off the site first to remove this.",
                missing.join(" and ")
            ));
        }

        audit::updated(&actor, AuditAction::PostUpdated, &before, &changed).await
    })
    .await?;
    inertia::flash("toast", "Changes saved.")?;

    Ok(redirect!(edit, &post))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    actions::posts::delete(&actor, post.id).await?;
    inertia::flash("toast", "Post deleted.")?;

    Ok(redirect!(index))
}

/// The categories in use, to choose from again.
async fn categories() -> laravel::Result<Vec<String>> {
    let mut categories: Vec<String> = Post::query()
        .filter(Post::category.is_not_null())
        .get()
        .await?
        .into_iter()
        .filter_map(|post| post.category)
        .collect();
    categories.sort();
    categories.dedup();

    Ok(categories)
}
