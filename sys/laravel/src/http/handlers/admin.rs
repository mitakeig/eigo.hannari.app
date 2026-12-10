use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;

/// Placeholder admin page (the real Admin screens are Step 06 and 08). Admin only: the route group
/// is behind `require_role(Role::Admin)`.
pub async fn index(user: Authenticated<User>) -> Page {
    inertia::render("Admin", props! { "name" => &user.name })
}
