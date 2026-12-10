use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, home};
use crate::http::middleware::require_role;
use crate::models::Role;

/// Every route is listed in the authorization matrix test (`tests/authorization_matrix.rs`).
/// Add new routes there too.
pub fn routes(route: &mut Router) {
    // Guests only. There is no registration, verification, reset or social-login route.
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    // Signed-in users (student or admin).
    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);
        route.post("/logout", auth::logout);

        // Admin only (404 for everyone else).
        route.middleware(require_role(Role::Admin)).group(|route| {
            route.get("/admin", admin::index);
        });
    });

    route.fallback(async || laravel::abort(404));
}
