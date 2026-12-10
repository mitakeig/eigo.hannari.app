use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::actions::rounds;
use crate::models::{Role, User};

/// The student's Home screen. The admin has no study screens: it gets a small page with a link to
/// the admin area.
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    if user.role == Role::Admin {
        return Ok(inertia::render(
            "admin/Home",
            props! { "name" => &user.name, "role" => "admin" },
        ));
    }
    let today = rounds::today_summary(user.id).await?;
    Ok(inertia::render("Home", props! { "today" => &today }))
}
