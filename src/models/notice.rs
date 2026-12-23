use laravel::db::Condition;
use laravel::model::model;
use laravel::time::Timestamp;

/// What the Tourkada team tells everyone who signs in, such as planned maintenance.
#[model]
pub struct Notice {
    pub id: u64,
    pub body: String,
    pub shows_until: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Notice {
    pub fn is_shown() -> Condition {
        Self::shows_until.gt(laravel::now().timestamp())
    }
}
