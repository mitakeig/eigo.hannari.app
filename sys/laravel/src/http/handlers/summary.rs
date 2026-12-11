//! The weekly summary (Step 13). The student's page and the admin's page are the same screen with
//! the same numbers; only one line of text differs (`viewer`). No user id comes from the request:
//! the student sees her own, the admin sees the one student's.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::summary;
use crate::models::{Role, User};

#[laravel::query]
pub struct Params {
    week: Option<String>,
}

pub async fn student(user: Authenticated<User>, Query(params): Query<Params>) -> laravel::Result<Page> {
    render(user.id, "student", "/summary", params).await
}

pub async fn admin(Query(params): Query<Params>) -> laravel::Result<Page> {
    // There is exactly one student account.
    let Some(student) = User::query().filter(User::role.eq(Role::Student)).first().await? else {
        laravel::abort!(404);
    };
    render(student.id, "admin", "/admin/summary", params).await
}

async fn render(user_id: u64, viewer: &str, path: &str, params: Params) -> laravel::Result<Page> {
    let week = summary::weekly(user_id, params.week.as_deref()).await?;
    Ok(inertia::render(
        "Summary",
        props! { "summary" => &week, "viewer" => viewer, "path" => path },
    ))
}
