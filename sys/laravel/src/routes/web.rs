use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::admin::{import, questions};
use crate::http::handlers::{api, auth, home, school, student, summary};
use crate::http::middleware::require_role;
use crate::models::Role;

/// Every route is listed in the authorization matrix test (`tests/authorization_matrix.rs`).
/// Add new routes there too.
pub fn routes(route: &mut Router) {
    // Guests only. There is no registration, verification, reset or social-login route.
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        // Step 16: the code step. Open only while a password has just been accepted.
        route.get("/login/verify", auth::show_verify);
        route.post("/login/verify", auth::verify);
        route.post("/login/verify/resend", auth::resend);
    });

    // Signed-in users (student or admin).
    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);
        route.post("/logout", auth::logout);

        // The student's screens and JSON API (the admin gets 404: it studies nothing).
        route.middleware(require_role(Role::Student)).group(|route| {
            route.get("/tower", student::tower);
            route.get("/review", student::review);
            route.get("/round", student::round);
            route.get("/settings", student::settings);
            route.put("/settings", student::update_settings);
            // Photos stay on the device: this is the only photo-related route, and it is GET only.
            route.get("/personalize", student::personalize);

            route.get("/summary", summary::student);
            route.get("/school", school::show);
            route.post("/api/school-mistakes", school::create);
            route.put("/api/school-mistakes/{question}", school::update);
            route.delete("/api/school-mistakes/{question}", school::destroy);

            route.get("/api/today", api::today);
            route.post("/api/rounds", api::start_round);
            route.post("/api/attempts", api::answer);
            route.get("/api/review/due", api::review_due);
            route.post("/api/diagnostic", api::start_diagnostic);
            route.get("/api/tower", api::tower);
        });

        // Admin only (404 for everyone else).
        route.middleware(require_role(Role::Admin)).group(|route| {
            route.get("/admin", questions::index);
            route.get("/admin/summary", summary::admin);
            route.get("/admin/import", import::show);
            route.post("/admin/import/preview", import::preview);
            route.post("/admin/import/commit", import::commit);
            route.get("/admin/questions/{question}", questions::edit);
            route.put("/admin/questions/{question}", questions::update);
            route.post("/admin/questions/{question}/approve", questions::approve);
            route.post("/admin/questions/{question}/retire", questions::retire);
            route.post("/admin/questions/{question}/replace", questions::replace);
            route.post("/admin/questions/approve", questions::bulk_approve);
            route.post("/admin/batches/approve", questions::batch_approve);
        });
    });

    route.fallback(async || laravel::abort(404));
}
