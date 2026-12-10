//! Step 09: PWA files are public, non-personal and served with the right cache headers.

use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_manifest_is_public_and_always_revalidated(app: Application) {
    let response = app.get("/manifest.webmanifest").await;
    response.assert_ok();
    response.assert_header("cache-control", "no-cache");
    response.assert_see("\"display\": \"standalone\"");
    response.assert_see("\"theme_color\": \"#2B4EFF\"");
}

#[laravel::test]
async fn the_service_worker_is_always_revalidated(app: Application) {
    let response = app.get("/sw.js").await;
    response.assert_ok();
    response.assert_header("cache-control", "no-cache");
}

#[laravel::test]
async fn the_service_worker_never_stores_pages_or_the_api(app: Application) {
    let source = app.get("/sw.js").await.text();
    // Navigations are network-only and fall back to the static offline page.
    assert!(source.contains("request.mode === 'navigate'"));
    assert!(source.contains("caches.match('/offline.html')"));
    // The only things ever put in a cache are /build assets.
    assert_eq!(source.matches("cache.put(").count(), 1);
    assert!(source.contains("url.pathname.startsWith('/build/')"));
    let code: String = source
        .lines()
        .filter(|l| !l.trim_start().starts_with(['/', '*']))
        .collect();
    assert!(!code.contains("/api"), "the worker code must not handle /api");
}

#[laravel::test]
async fn the_offline_page_is_static_and_explains_the_situation(app: Application) {
    let response = app.get("/offline.html").await;
    response.assert_ok();
    response.assert_header("cache-control", "no-cache");
    response.assert_see("Connection needed");
    response.assert_see("接続が必要です");
}

#[laravel::test]
async fn icons_are_public_and_cached_for_a_day(app: Application) {
    for icon in [
        "icon-192.png",
        "icon-512.png",
        "icon-maskable-512.png",
        "apple-touch-icon.png",
    ] {
        let response = app.get(format!("/icons/{icon}")).await;
        response.assert_ok();
        response.assert_header("cache-control", "public, max-age=86400");
    }
}

#[laravel::test]
async fn the_login_page_links_the_manifest_and_icons(app: Application) {
    let response = app.get("/login").await;
    response.assert_see("rel=\"manifest\" href=\"/manifest.webmanifest\"");
    response.assert_see("apple-touch-icon");
    response.assert_see("name=\"theme-color\"");
}
