use laravel::http::{Next, Request, Response, middleware};

/// Global: every response is private (`Cache-Control: no-store`) and not indexable
/// (`X-Robots-Tag: noindex, nofollow`) — this app holds one student's study history.
/// Built assets under `/build/` are public and content-hashed, so they are cached for a year (`immutable`).
#[middleware]
pub async fn private_responses(request: Request, next: Next) -> Response {
    let is_asset = request.path().starts_with("/build/");
    let response = next.run(request).await.with_header("x-robots-tag", "noindex, nofollow");
    if is_asset {
        if response.status().is_success() {
            response.with_header("cache-control", "public, max-age=31536000, immutable")
        } else {
            response
        }
    } else {
        response.with_header("cache-control", "no-store")
    }
}
