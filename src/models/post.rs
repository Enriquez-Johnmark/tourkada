use laravel::db::{Condition, Json};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::pictures;

/// The picture above a post and in lists. See `pictures::files` for its file names.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cover {
    pub name: String,
    pub width: i32,
    pub height: i32,
    /// What it shows, for people who can't see it.
    pub description: String,
}

impl Cover {
    pub fn files(&self) -> Vec<String> {
        pictures::files(&self.name, self.width)
    }
}

/// A story on the company's blog.
#[model]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    /// Markdown. The page draws it without any HTML in it.
    pub body: Option<String>,
    pub category: Option<String>,
    pub tags: Json<Vec<String>>,
    pub cover: Option<Json<Cover>>,
    /// Nothing for a draft. A post in the future appears by itself, because every public query uses `is_live`.
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Post {
    /// The posts that visitors may read now.
    pub fn is_live() -> Condition {
        Self::published_at.le(laravel::now().timestamp())
    }

    pub fn missing_for_publication(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();

        if self.summary.is_none() {
            missing.push("a summary");
        }

        if self.body.is_none() {
            missing.push("the text");
        }

        missing
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            title: "What to pack for Bohol",
            slug: format!("post-{}", laravel::str::random(8).to_lowercase()),
            summary: fake.sentence(),
            body: "Bring a hat.\n\n## Shoes\n\nWear **closed** shoes.",
            tags: Vec::<String>::new(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.published_at(laravel::now()))
    }
}
