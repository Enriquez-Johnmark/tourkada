use laravel::inertia::{self, Page};

/// Where every setting is. Each has a page of its own, so nobody has to read them all to change one.
pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render("settings/Index", ()))
}
