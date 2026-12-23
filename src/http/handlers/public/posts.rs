use laravel::head::schema::{BlogPosting, Organization};
use laravel::head::{self, Head, OgImage, OgType, Robots};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::public::places::slug_of;
use crate::models::{Company, Post};
use crate::{pictures, tenancy};

/// How many posts a page about something else shows.
const NEWEST: usize = 3;

#[laravel::query]
pub struct BlogFilters {
    category: Option<String>,
    tag: Option<String>,
}

pub async fn index(Query(filters): Query<BlogFilters>) -> laravel::Result<Page> {
    let mut query = Post::query().filter(Post::is_live());

    if let Some(category) = &filters.category {
        query = query.filter(Post::category.eq(category.as_str()));
    }

    if let Some(tag) = &filters.tag {
        query = query.filter(Post::tags.json_contains([tag.as_str()]));
    }

    let posts = query
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(12)
        .await?
        .with_query_string()
        .map(|post| in_list(&post));

    let company = tenancy::company().await?;
    let mut about = Head::new()
        .title("Travel stories and tips")
        .description(format!("Stories and travel tips from {}.", company.name))
        .og_type(OgType::Website)
        .paginated(&posts);

    // The full list has these posts too, so a search needs only that one...
    if filters.category.is_some() || filters.tag.is_some() {
        about = about.robots([Robots::NoIndex, Robots::Follow]);
    }

    head::merge(about);

    Ok(inertia::render(
        "public/Blog",
        props! { "posts" => posts, "category" => filters.category, "tag" => filters.tag },
    ))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let post = Post::query()
        .filter(Post::slug.eq(&slug) & Post::is_live())
        .first()
        .await?
        .or_abort(404)?;
    let more = newest(Some(post.id)).await?;

    head::merge(about_post(&tenancy::company().await?, &post));

    Ok(inertia::render(
        "public/Post",
        props! {
            "post" => in_list(&post),
            "body" => post.body,
            "tags" => post.tags,
            "more" => more,
        },
    ))
}

/// The newest posts about a place: those with its name in the title or as a tag.
pub async fn about(place: &str) -> laravel::Result<Vec<Value>> {
    let posts = Post::query()
        .filter(Post::is_live())
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .get()
        .await?;
    // Whole words only, so a post about Panglao isn't one about Pan...
    let names = |text: &str| format!("-{}-", slug_of(text)).contains(&format!("-{place}-"));

    Ok(posts
        .iter()
        .filter(|post| names(&post.title) || post.tags.iter().any(|tag| slug_of(tag) == place))
        .take(NEWEST)
        .map(in_list)
        .collect())
}

/// The newest posts, without the one that is open.
pub async fn newest(except: Option<u64>) -> laravel::Result<Vec<Value>> {
    let mut query = Post::query().filter(Post::is_live());

    if let Some(id) = except {
        query = query.filter(Post::id.ne(id));
    }

    Ok(query
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .limit(NEWEST as u64)
        .get()
        .await?
        .iter()
        .map(in_list)
        .collect())
}

/// The address of a post's page.
pub fn path(post: &Post) -> String {
    format!("/blog/{}", post.slug)
}

/// What search engines and shared links say about a post.
fn about_post(company: &Company, post: &Post) -> Head {
    let site = tenancy::company_url(&company.slug);
    let mut head = Head::new().title(&post.title).canonical().og_type(OgType::Article);
    let mut article = BlogPosting::new()
        .headline(&post.title)
        .url(format!("{site}{}", path(post)))
        .date_modified(post.updated_at)
        .publisher(Organization::new().name(&company.name).url(format!("{site}/")));

    if let Some(moment) = post.published_at {
        article = article.date_published(moment);
    }

    if let Some(summary) = &post.summary {
        head = head.description(summary);
        article = article.description(summary);
    }

    if let Some(cover) = &post.cover {
        head = head.link(pictures::preload(
            &cover.name,
            cover.width,
            "(min-width: 1280px) 76rem, 92vw",
        ));
    }

    if let Some(cover) = &post.cover
        && let Some(file) = pictures::files(&cover.name, cover.width).pop()
    {
        let address = format!("{site}/pictures/{file}");
        head = head.og_image(OgImage::new(&address).alt(&cover.description));
        article = article.image(address);
    }

    head.schema(article)
}

fn in_list(post: &Post) -> Value {
    json!({
        "slug": post.slug,
        "title": post.title,
        "summary": post.summary,
        "category": post.category,
        "cover": post.cover,
        "published_at": post.published_at,
    })
}
