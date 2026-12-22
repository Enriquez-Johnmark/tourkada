use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AuditArea, AuditLog};

#[laravel::query]
pub struct AuditFilters {
    area: Option<AuditArea>,
    #[default]
    search: String,
}

pub async fn index(Query(filters): Query<AuditFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let mut query = AuditLog::query();

    if let Some(area) = filters.area {
        query = query.filter(AuditLog::area.eq(area));
    }

    if !search.is_empty() {
        query = query.filter(AuditLog::actor_name.contains(search) | AuditLog::subject_label.contains(search));
    }

    let entries = query
        .order_by(AuditLog::id.desc())
        .paginate(30)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "audit/Index",
        props! { "entries" => entries, "area" => filters.area, "search" => search },
    ))
}
