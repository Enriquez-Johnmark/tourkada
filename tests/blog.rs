use app::models::{AuditAction, AuditLog, Post, User};
use app::testing::{isla_verde, red_carabao};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

fn a_post() -> serde_json::Value {
    json!({
        "title": "What to pack for Bohol",
        "slug": "what-to-pack",
        "summary": "Six things you'll be glad you brought.",
        "body": "Bring a hat.",
        "category": "Travel tips",
        "tags": ["bohol", "packing"],
    })
}

async fn post_named(slug: &str) -> laravel::Result<Post> {
    Post::query().filter(Post::slug.eq(slug)).first_or_fail().await
}

#[laravel::test]
async fn a_draft_is_for_staff_until_someone_publishes_it(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let mia = User::factory().create().await?;

    app.post("/posts")
        .acting_as(&mia)
        .json(a_post())
        .await
        .assert_valid(&[]);
    let post = post_named("what-to-pack").await?;
    assert_eq!(post.published_at, None);

    app.get("/blog")
        .await
        .assert_inertia()
        .has_count("posts.data", 0)
        .equals("site.has.posts", false);
    app.get("/blog/what-to-pack").await.assert_not_found();

    app.post(format!("/posts/{}/publication", post.id))
        .acting_as(&mia)
        .await
        .assert_valid(&[]);

    app.get("/blog")
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("site.has.posts", true);
    app.get("/blog/what-to-pack")
        .await
        .assert_inertia()
        .component("public/Post")
        .equals("post.title", "What to pack for Bohol")
        .equals("body", "Bring a hat.")
        .equals("tags", json!(["bohol", "packing"]))
        .missing("post.id");

    app.delete(format!("/posts/{}/publication", post.id))
        .acting_as(&mia)
        .await
        .assert_valid(&[]);
    app.get("/blog/what-to-pack").await.assert_not_found();

    let actions: Vec<AuditAction> = AuditLog::query()
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(
        actions,
        [
            AuditAction::PostCreated,
            AuditAction::PostPublished,
            AuditAction::PostUnpublished
        ]
    );

    Ok(())
}

#[laravel::test]
async fn a_scheduled_post_appears_on_time(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let post = create!(Post::factory() { slug: "habagat" }).await?;
    app.travel_to("2027-01-04T01:00:00Z".parse::<laravel::time::Timestamp>()?);

    // Nine in the morning in the Philippines is one in the morning for the server...
    app.post(format!("/posts/{}/publication", post.id))
        .acting_as(&ana)
        .json(json!({ "publish_at": "2027-01-04T09:30" }))
        .await
        .assert_valid(&[]);
    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&ana)
        .await
        .assert_inertia()
        .equals("is_live", false);
    app.get("/posts?status=scheduled")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .has_count("posts.data", 1);

    app.travel(29.minutes());
    app.get("/blog/habagat").await.assert_not_found();
    app.get("/blog").await.assert_inertia().has_count("posts.data", 0);

    app.travel(1.minute());
    app.get("/blog/habagat").await.assert_ok();
    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&ana)
        .await
        .assert_inertia()
        .equals("is_live", true);
    app.get("/blog").await.assert_inertia().has_count("posts.data", 1);
    app.get("/posts?status=scheduled")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .has_count("posts.data", 0);
    app.get("/posts?status=published")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .has_count("posts.data", 1);

    Ok(())
}

#[laravel::test]
async fn a_post_needs_a_summary_text_and_a_time_to_come(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let ana = User::factory().admin().create().await?;
    let empty = create!(Post::factory() { summary: None::<String>, body: None::<String> }).await?;
    let ready = create!(Post::factory() { slug: "ready" }).await?;
    let publish = |id: u64, at: Option<&'static str>| {
        app.post(format!("/posts/{id}/publication"))
            .acting_as(&ana)
            .json(json!({ "publish_at": at }))
    };

    publish(empty.id, None).await.assert_invalid(&["status"]);

    for at in ["2020-01-01T09:00", "2099-01-01T09:00", "soon"] {
        publish(ready.id, Some(at)).await.assert_invalid(&["publish_at"]);
    }

    publish(ready.id, None).await.assert_valid(&[]);
    publish(ready.id, None).await.assert_invalid(&["status"]);

    // What is on the site keeps its text...
    app.put(format!("/posts/{}", ready.id))
        .acting_as(&ana)
        .json(json!({ "title": "Ready", "slug": "ready", "summary": "Yes.", "body": null }))
        .await
        .assert_invalid(&["status"]);
    assert!(post_named("ready").await?.body.is_some());

    app.delete(format!("/posts/{}/publication", empty.id))
        .acting_as(&ana)
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn visitors_browse_by_category_and_tag(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    create!(Post::factory().published() { slug: "tips", category: "Travel tips", tags: vec!["bohol".to_owned(), "food".to_owned()] }).await?;
    create!(Post::factory().published() { slug: "news", category: "News", tags: vec!["bohol".to_owned()] }).await?;
    create!(Post::factory() { slug: "draft", category: "News", tags: vec!["food".to_owned()] }).await?;

    let slugs = async |address: &str| {
        let mut found = Vec::new();
        app.get(address)
            .await
            .assert_inertia()
            .satisfies("posts.data", |posts: Vec<serde_json::Value>| {
                found = posts
                    .iter()
                    .map(|post| post["slug"].as_str().unwrap_or_default().to_owned())
                    .collect();
                true
            });
        found
    };

    assert_eq!(slugs("/blog").await, ["news", "tips"]);
    assert_eq!(slugs("/blog?category=News").await, ["news"]);
    assert_eq!(slugs("/blog?tag=food").await, ["tips"]);
    assert_eq!(slugs("/blog?tag=bohol&category=Travel%20tips").await, ["tips"]);

    // The page of one post suggests the others, never itself or a draft...
    app.get("/blog/tips")
        .await
        .assert_inertia()
        .has_count("more", 1)
        .equals("more.0.slug", "news");

    Ok(())
}

#[laravel::test]
async fn the_blog_shows_only_its_own_company(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    isla_verde("owner@isla-verde.test").await?;
    let ana = User::factory().admin().create().await?;

    app.get("/blog")
        .await
        .assert_inertia()
        .has_count("posts.data", 0)
        .equals("site.has.posts", false);
    app.get("/blog/isla-verde-stories").await.assert_not_found();
    app.get("http://isla-verde.tourkada.test/blog/isla-verde-stories")
        .await
        .assert_ok();

    // Each company has web addresses of its own...
    let mut post = a_post();
    post["slug"] = json!("isla-verde-stories");
    app.post("/posts")
        .acting_as(&ana)
        .json(post.clone())
        .await
        .assert_valid(&[]);
    app.post("/posts")
        .acting_as(&ana)
        .json(post)
        .await
        .assert_invalid(&["slug"]);

    Ok(())
}
