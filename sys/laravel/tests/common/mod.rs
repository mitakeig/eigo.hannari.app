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

pub const EMAIL: &str = "alice@example.test";

/// A user whose sign-in needs an emailed code (fictional address).
pub async fn user_with_2fa(login: &str, role: Role) -> User {
    create!(User {
        name: format!("Demo {login}"),
        login_name: login,
        role,
        email: Some(EMAIL.to_string()),
        two_factor_enabled: true,
        password: PASSWORD
    })
    .await
    .unwrap()
}
