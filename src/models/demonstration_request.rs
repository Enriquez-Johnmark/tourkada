use laravel::model::model;
use laravel::time::Timestamp;

/// Someone at a tour company who wants to see Tourkada. Only the Tourkada team can read it.
#[model]
pub struct DemonstrationRequest {
    pub id: u64,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: Option<String>,
    pub message: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
