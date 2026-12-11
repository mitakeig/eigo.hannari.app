//! The authorization matrix (CLAUDE.md: "Every new route must be added to the matrix").
//!
//! Every route in `route:list` must have a row here, and each row says what a guest, the student
//! and the admin get. A route missing from the table fails `every_route_is_in_the_matrix`, so a new
//! route cannot ship without someone deciding who may use it.
//!
//! When you add a route: add it to `MATRIX` with the status for each role.

mod common;

use common::{admin, student};
use laravel::testing::prelude::*;

/// What a request gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Expect {
    /// 200.
    Ok,
    /// 302 to this location.
    RedirectTo(&'static str),
    /// 404 (also used to hide a page's existence).
    NotFound,
    /// A guest: sent to the login page (a browser) or answered 401 (a JSON client).
    LoginRequired,
    /// A rejected form: 422, or a redirect back with errors.
    Invalid,
    /// This exact status (for example 409: allowed, but nothing to do yet).
    Status(u16),
    /// Any redirect (an action that succeeded and sends the browser on).
    Redirect,
}

struct Row {
    method: &'static str,
    uri: &'static str,
    guest: Expect,
    student: Expect,
    admin: Expect,
}

use Expect::*;

const fn row(method: &'static str, uri: &'static str, guest: Expect, student: Expect, admin: Expect) -> Row {
    Row {
        method,
        uri,
        guest,
        student,
        admin,
    }
}

const LOGIN: Expect = LoginRequired;

#[rustfmt::skip]
const MATRIX: &[Row] = &[
    // Health check: public by design (used by Docker and the deploy script). No data.
    row("GET", "/up", Ok, Ok, Ok),
    // Sign in: guests only.
    row("GET", "/login", Ok, RedirectTo("/"), RedirectTo("/")),
    row("POST", "/login", Invalid, RedirectTo("/"), RedirectTo("/")),
    // The code step (Step 16): open only while a password was just accepted. With no pending
    // sign-in a guest is sent back to the login page; signed-in users are sent home.
    row("GET", "/login/verify", RedirectTo("/login"), RedirectTo("/"), RedirectTo("/")),
    row("POST", "/login/verify", Invalid, RedirectTo("/"), RedirectTo("/")),
    row("POST", "/login/verify/resend", RedirectTo("/login"), RedirectTo("/"), RedirectTo("/")),
    // Home and sign out: any signed-in user.
    row("GET", "/", LOGIN, Ok, Ok),
    row("POST", "/logout", LOGIN, RedirectTo("/login"), RedirectTo("/login")),
    // The student's JSON API: the student only (the admin gets 404). With no questions yet, starting
    // a round answers 409; an empty answer is rejected.
    row("GET", "/tower", LOGIN, Ok, NotFound),
    row("GET", "/review", LOGIN, Ok, NotFound),
    row("GET", "/round", LOGIN, Ok, NotFound),
    row("GET", "/settings", LOGIN, Ok, NotFound),
    row("PUT", "/settings", LOGIN, Invalid, NotFound),
    // Step 15: the page only; photos never reach the server (see tests/photos.rs).
    row("GET", "/personalize", LOGIN, Ok, NotFound),
    row("GET", "/api/today", LOGIN, Ok, NotFound),
    row("POST", "/api/rounds", LOGIN, Status(409), NotFound),
    row("POST", "/api/attempts", LOGIN, Invalid, NotFound),
    row("GET", "/api/review/due", LOGIN, Ok, NotFound),
    row("POST", "/api/diagnostic", LOGIN, Status(409), NotFound),
    row("GET", "/api/tower", LOGIN, Ok, NotFound),
    // School-test mistakes (student only). An empty form is rejected; a question that is not the
    // student's own (here a bank question) answers 404 on delete.
    row("GET", "/summary", LOGIN, Ok, NotFound),
    row("GET", "/school", LOGIN, Ok, NotFound),
    row("POST", "/api/school-mistakes", LOGIN, Invalid, NotFound),
    row("PUT", "/api/school-mistakes/{question}", LOGIN, Invalid, NotFound),
    row("DELETE", "/api/school-mistakes/{question}", LOGIN, NotFound, NotFound),
    // Admin area: admin only; the student gets a 404 so the page's existence is not revealed.
    row("GET", "/admin", LOGIN, NotFound, Ok),
    // The admin sees the one student's summary (the same one the student sees).
    row("GET", "/admin/summary", LOGIN, NotFound, Ok),
    row("GET", "/admin/import", LOGIN, NotFound, Ok),
    row("POST", "/admin/import/preview", LOGIN, NotFound, Invalid),
    row("POST", "/admin/import/commit", LOGIN, NotFound, Invalid),
    row("GET", "/admin/questions/{question}", LOGIN, NotFound, Ok),
    row("PUT", "/admin/questions/{question}", LOGIN, NotFound, Invalid),
    row("POST", "/admin/questions/{question}/approve", LOGIN, NotFound, Invalid),
    row("POST", "/admin/questions/{question}/retire", LOGIN, NotFound, Redirect),
    row("POST", "/admin/questions/{question}/replace", LOGIN, NotFound, Redirect),
    row("POST", "/admin/questions/approve", LOGIN, NotFound, Invalid),
    row("POST", "/admin/batches/approve", LOGIN, NotFound, Invalid),
    // Anything else.
    row("GET", "/{fallback}", NotFound, NotFound, NotFound),
];

/// Routes the framework itself registers. Each is named here so a change is noticed.
/// `route.rs` explains why each is acceptable.
const FRAMEWORK_ROUTES: &[(&str, &str)] = &[
    // Accepts only signed URLs that this app never creates.
    ("GET|POST|HEAD", "/_workflow/resume"),
];

/// Creates a draft question so that `{question}` routes have a real row to point at.
async fn a_question_id() -> u64 {
    use app::models::{Question, QuestionStatus, Topic};
    use laravel::model::create;
    let name = format!(
        "topic-{}",
        NEXT_TOPIC.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let topic = create!(Topic { name }).await.unwrap();
    create!(Question {
        topic_id: topic.id,
        level: "Eiken Pre-2",
        stem: "We ____ home.",
        options: laravel::db::Json(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
        answer_index: 0i16,
        explanation: "e",
        status: QuestionStatus::Draft,
    })
    .await
    .unwrap()
    .id
}

static NEXT_TOPIC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

async fn request(app: &Application, row: &Row, who: Option<&app::models::User>) -> laravel::testing::TestResponse {
    let mut uri = if row.uri == "/{fallback}" {
        "/no-such-page".to_string()
    } else {
        row.uri.to_string()
    };
    if uri.contains("{question}") {
        // A fresh question per request, so one row's action (retire, replace) can't affect the next.
        uri = uri.replace("{question}", &a_question_id().await.to_string());
    }
    // Empty bodies: a valid request would change data, and the matrix only asks who is let in.
    let empty = serde_json::json!({});
    match (row.method, who) {
        ("GET", None) => app.get(uri).await,
        ("GET", Some(user)) => app.get(uri).acting_as(user).await,
        ("POST", None) => app.post(uri).json(&empty).await,
        ("POST", Some(user)) => app.post(uri).json(&empty).acting_as(user).await,
        ("PUT", None) => app.put(uri).json(&empty).await,
        ("PUT", Some(user)) => app.put(uri).json(&empty).acting_as(user).await,
        ("DELETE", None) => app.delete(uri).await,
        ("DELETE", Some(user)) => app.delete(uri).acting_as(user).await,
        (method, _) => panic!("add {method} to the matrix runner"),
    }
}

fn check(response: &laravel::testing::TestResponse, expect: Expect, what: &str) {
    match expect {
        Ok => {
            response.assert_ok();
        }
        RedirectTo(location) => {
            response.assert_redirect_to(location);
        }
        NotFound => {
            response.assert_not_found();
        }
        LoginRequired => {
            if response.status().as_u16() != 401 {
                response.assert_redirect_to("/login");
            }
        }
        Status(code) => assert_eq!(response.status().as_u16(), code, "{what}"),
        Redirect => {
            response.assert_redirect();
        }
        Invalid => {
            // A failed validation sends the browser back with errors (302) or answers 422 to JSON.
            assert!(
                response.status().as_u16() == 422 || response.status().is_redirection(),
                "{what}: expected validation failure, got {}",
                response.status()
            );
        }
    }
}

#[laravel::test]
async fn each_row_gives_guest_student_and_admin_the_listed_answer(app: Application) {
    let (student, admin) = (student().await, admin().await);
    for row in MATRIX {
        let what = format!("{} {}", row.method, row.uri);
        check(&request(&app, row, None).await, row.guest, &format!("guest {what}"));
        check(
            &request(&app, row, Some(&student)).await,
            row.student,
            &format!("student {what}"),
        );
        check(
            &request(&app, row, Some(&admin)).await,
            row.admin,
            &format!("admin {what}"),
        );
    }
}

#[laravel::test]
async fn every_route_is_in_the_matrix(app: Application) {
    let output = app.command("route:list").await;
    let listing = output.output().to_string();

    let mut unknown = Vec::new();
    for line in listing.lines().skip(1) {
        let mut parts = line.split_whitespace();
        let (Some(methods), Some(uri)) = (parts.next(), parts.next()) else {
            continue;
        };
        let in_matrix = MATRIX
            .iter()
            .any(|row| row.uri == uri && methods.split('|').any(|m| m == row.method));
        let framework = FRAMEWORK_ROUTES.iter().any(|(m, u)| *m == methods && *u == uri);
        if !in_matrix && !framework {
            unknown.push(format!("{methods} {uri}"));
        }
    }
    assert!(
        unknown.is_empty(),
        "these routes are not in the authorization matrix (tests/authorization_matrix.rs): {unknown:?}\n\n{listing}"
    );
}

#[laravel::test]
async fn every_matrix_row_is_a_real_route(app: Application) {
    let output = app.command("route:list").await;
    let listing = output.output().to_string();
    for row in MATRIX.iter().filter(|r| r.uri != "/up") {
        // (`/up` is registered by `.health()`, which `route:list` does not show.)
        let found = listing.lines().any(|line| {
            let mut p = line.split_whitespace();
            matches!((p.next(), p.next()), (Some(m), Some(u)) if u == row.uri && m.split('|').any(|x| x == row.method))
        });
        assert!(
            found,
            "matrix row {} {} is not in route:list (stale row?)\n\n{listing}",
            row.method, row.uri
        );
    }
}

#[laravel::test]
async fn the_framework_workflow_route_refuses_unsigned_requests(app: Application) {
    // Not part of the product. Without a valid signature it must never succeed.
    assert!(!app.get("/_workflow/resume").await.status().is_success());
}
