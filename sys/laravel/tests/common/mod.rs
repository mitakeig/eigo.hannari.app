#![allow(dead_code)]

use app::models::{Role, User};
use laravel::model::create;

pub const PASSWORD: &str = "correct horse battery staple";

pub async fn make_user(login: &str, role: Role) -> User {
    create!(User {
        name: format!("Demo {login}"),
        login_name: login,
        role,
        password: PASSWORD
    })
    .await
    .unwrap()
}

pub async fn student() -> User {
    make_user("student1", Role::Student).await
}

pub async fn admin() -> User {
    make_user("admin1", Role::Admin).await
}
