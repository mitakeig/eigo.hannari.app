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
    /// 422 (validation) — a guest posting an empty login form.
    Invalid,
}

struct Row {
    method: &'static str,
    uri: &'static str,
    guest: Expect,
    student: Expect,
    admin: Expect,
}

use Expect::*;

const MATRIX: &[Row] = &[
    // Health check: public by design (used by Docker and the deploy script). No data.
    Row {
        method: "GET",
        uri: "/up",
        guest: Ok,
        student: Ok,
        admin: Ok,
    },
    // Sign in: guests only.
    Row {
        method: "GET",
        uri: "/login",
        guest: Ok,
        student: RedirectTo("/"),
        admin: RedirectTo("/"),
    },
    Row {
        method: "POST",
        uri: "/login",
        guest: Invalid,
        student: RedirectTo("/"),
        admin: RedirectTo("/"),
    },
    // Home and sign out: any signed-in user.
    Row {
        method: "GET",
        uri: "/",
        guest: RedirectTo("/login"),
        student: Ok,
        admin: Ok,
    },
    Row {
        method: "POST",
        uri: "/logout",
        guest: RedirectTo("/login"),
        student: RedirectTo("/login"),
        admin: RedirectTo("/login"),
    },
    // Admin area: admin only; the student gets a 404 so the page's existence is not revealed.
    Row {
        method: "GET",
        uri: "/admin",
        guest: RedirectTo("/login"),
        student: NotFound,
        admin: Ok,
    },
    // Anything else.
    Row {
        method: "GET",
        uri: "/{fallback}",
        guest: NotFound,
        student: NotFound,
        admin: NotFound,
    },
];

/// Routes the framework itself registers. Each is named here so a change is noticed.
/// `route.rs` explains why each is acceptable.
const FRAMEWORK_ROUTES: &[(&str, &str)] = &[
    // Accepts only signed URLs that this app never creates.
    ("GET|POST|HEAD", "/_workflow/resume"),
];

async fn request(app: &Application, row: &Row, who: Option<&app::models::User>) -> laravel::testing::TestResponse {
    let uri = if row.uri == "/{fallback}" {
        "/no-such-page"
    } else {
        row.uri
    };
    let uri = uri.to_string();
    match (row.method, who) {
        ("GET", None) => app.get(uri).await,
        ("GET", Some(user)) => app.get(uri).acting_as(user).await,
        ("POST", None) => app.post(uri).form([("login_name", ""), ("password", "")]).await,
        ("POST", Some(user)) => {
            app.post(uri)
                .form([("login_name", ""), ("password", "")])
                .acting_as(user)
                .await
        }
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
