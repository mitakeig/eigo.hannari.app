use laravel::http::{Next, Request, Response, middleware};

/// Global: every response is private (`Cache-Control: no-store`) and not indexable
/// (`X-Robots-Tag: noindex, nofollow`) — this app holds one student's study history.
///
/// Static, non-personal files get their own caching:
/// - `/build/*` is content-hashed, so it is cached for a year (`immutable`).
/// - `/sw.js`, `/manifest.webmanifest` and `/offline.html` must always be revalidated (`no-cache`),
///   otherwise a new release would not reach the phone.
/// - `/icons/*` change rarely: one day.
#[middleware]
pub async fn private_responses(request: Request, next: Next) -> Response {
    let path = request.path().to_owned();
    let response = next.run(request).await.with_header("x-robots-tag", "noindex, nofollow");
    let static_policy = if path.starts_with("/build/") {
        Some("public, max-age=31536000, immutable")
    } else if path.starts_with("/icons/") {
        Some("public, max-age=86400")
    } else if matches!(path.as_str(), "/sw.js" | "/manifest.webmanifest" | "/offline.html") {
        Some("no-cache")
    } else {
        None
    };
    match static_policy {
        Some(policy) if response.status().is_success() => response.with_header("cache-control", policy),
        Some(_) => response,
        None => response.with_header("cache-control", "no-store"),
    }
}
