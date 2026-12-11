//! Step 15: photos stay on the student's device. The server has a page for them and nothing that can
//! receive a picture.

mod common;

use std::fs;

use common::{admin, student};
use laravel::testing::prelude::*;

fn read(relative: &str) -> String {
    fs::read_to_string(format!("{}/{relative}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn rust_sources(dir: &str, out: &mut Vec<String>) {
    for entry in fs::read_dir(format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let path = entry.unwrap().path();
        let relative = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            rust_sources(&relative, out);
        } else if relative.ends_with(".rs") {
            out.push(relative);
        }
    }
}

#[laravel::test]
async fn the_student_sees_the_photos_page_and_the_admin_does_not(app: Application) {
    let me = student().await;
    let boss = admin().await;
    let page = app.get("/personalize").acting_as(&me).await;
    page.assert_ok().assert_see("Personalize");
    page.assert_header("cache-control", "no-store");
    app.get("/personalize").acting_as(&boss).await.assert_not_found();
}

#[laravel::test]
async fn the_page_carries_no_photo_data(app: Application) {
    let me = student().await;
    let page = app.get("/personalize").acting_as(&me).await;
    let body = page.text();
    // The page's own data is empty: no image, no data URL, no list of photos.
    assert!(!body.contains("data:image"), "no inline image");
    assert!(!body.contains("blob:"), "no object URL is rendered by the server");
}

#[laravel::test]
async fn nothing_on_the_server_can_receive_a_photo(app: Application) {
    let me = student().await;
    for uri in [
        "/personalize",
        "/personalize/photo",
        "/photos",
        "/photo",
        "/api/photos",
        "/api/photo",
        "/api/personalize",
        "/upload",
        "/api/upload",
    ] {
        for response in [
            app.post(uri).acting_as(&me).await,
            app.put(uri).acting_as(&me).await,
            app.delete(uri).acting_as(&me).await,
        ] {
            let status = response.status().as_u16();
            assert!(status == 404 || status == 405, "{uri} answered {status}");
        }
    }
}

#[test]
fn the_only_photo_route_is_a_get_and_no_code_handles_uploads() {
    let routes = read("src/routes/web.rs");
    let photo_lines: Vec<&str> = routes
        .lines()
        .filter(|line| {
            let lower = line.to_lowercase();
            (lower.contains("personalize") || lower.contains("photo") || lower.contains("upload"))
                && !line.trim_start().starts_with("//")
        })
        .collect();
    assert_eq!(photo_lines.len(), 1, "{photo_lines:?}");
    assert!(photo_lines[0].contains("route.get(\"/personalize\""), "{photo_lines:?}");

    let mut files = Vec::new();
    rust_sources("src", &mut files);
    assert!(!files.is_empty());
    for file in files {
        let source = read(&file);
        for word in ["UploadedFile", "multipart", "Multipart"] {
            assert!(!source.contains(word), "{file} handles uploads (`{word}`)");
        }
    }
}

#[laravel::test]
async fn the_service_worker_does_not_touch_photos(app: Application) {
    let source = app.get("/sw.js").await.text();
    for word in ["indexedDB", "eigo-photos", "blob:", "/personalize"] {
        assert!(!source.contains(word), "sw.js mentions `{word}`");
    }
}
