use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// What the company says about a place it goes to. It stays when the last trip there ends, and shows again with the next.
#[model]
pub struct PlaceText {
    pub id: u64,
    /// The last part of the place's address. See `public::places::slug_of`.
    pub slug: String,
    pub name: String,
    /// Markdown. The page draws it without any HTML in it.
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(PlaceText)]
pub struct PlaceTextFactory;

impl PlaceTextFactory {
    fn definition(faker: &mut Faker) -> impl IntoCreate<PlaceText> {
        let number = faker.unique().number(1..=99_999);

        create!(PlaceText {
            slug: format!("island-{number}"),
            name: format!("Island {number}"),
            body: "An island of round hills and quiet rivers.",
        })
    }
}
