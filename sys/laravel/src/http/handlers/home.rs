use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;

/// Placeholder home (the real Home screen is Step 08). Shows who is signed in.
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> Page {
    inertia::render("Home", props! { "name" => &user.name, "role" => user.role })
}
