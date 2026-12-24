use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

/// What browsers may run, and what they may keep.
#[middleware]
pub async fn browser_rules(request: Request, next: Next) -> Response {
    // Each build and each new version gives these files a new name, so a copy never goes out of date...
    let is_forever = ["/build/assets/", "/fonts/"]
        .iter()
        .any(|folder| request.path().starts_with(folder));
    let is_secure = request.is_secure();
    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);

    let mut response = next.run(request).await;

    if is_forever && response.status().is_success() {
        response = response.with_header("cache-control", "public, max-age=31536000, immutable");
    }

    if is_secure {
        response = response.with_header("strict-transport-security", "max-age=31536000");
    }

    // Vite's own server runs scripts from another address while someone works on the pages...
    if laravel::config().app.public_path("hot").exists() {
        return response;
    }

    response.with_header("content-security-policy", policy(&nonce))
}

/// Only our own scripts run, so text that someone slipped into a page stays text. Styles may be inline, because the
/// menus and dialogs write theirs into the page.
fn policy(nonce: &str) -> String {
    [
        "default-src 'self'",
        &format!("script-src 'nonce-{nonce}' 'strict-dynamic'"),
        // Shows a kept trip when there is no signal...
        "worker-src 'self'",
        "style-src 'self' 'unsafe-inline'",
        "img-src 'self' data: blob:",
        // Videos, once a guest presses play...
        "frame-src https://www.youtube-nocookie.com https://player.vimeo.com",
        "object-src 'none'",
        "base-uri 'none'",
        "form-action 'self'",
        "frame-ancestors 'self'",
    ]
    .join("; ")
}
