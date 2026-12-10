//! `user:create`: one student and one admin, password asked for interactively.

mod common;

use app::models::{Role, User};
use common::{PASSWORD, make_user};
use laravel::testing::prelude::*;

fn with_password(command: laravel::testing::TestCommand) -> laravel::testing::TestCommand {
    command
        .expects_password("Password", PASSWORD)
        .expects_password("Password again", PASSWORD)
}

#[laravel::test]
async fn it_creates_the_student_who_can_then_sign_in(app: Application) {
    with_password(app.command("user:create --role student --name Kana --login Kana-1"))
        .await
        .assert_successful();

    let user = User::query().first().await.unwrap().unwrap();
    assert_eq!((user.login_name.as_str(), user.role), ("kana-1", Role::Student));
    app.post("/login")
        .form([("login_name", "kana-1"), ("password", PASSWORD)])
        .await
        .assert_authenticated_as(&user);
}

#[laravel::test]
async fn it_creates_the_admin(app: Application) {
    with_password(app.command("user:create --role admin --name Parent --login parent"))
        .await
        .assert_successful();
    assert_eq!(User::query().first().await.unwrap().unwrap().role, Role::Admin);
}

#[laravel::test]
async fn a_second_student_is_refused(app: Application) {
    make_user("first", Role::Student).await;
    app.command("user:create --role student --name Two --login second")
        .await
        .assert_failed()
        .assert_error_output_contains("only one is allowed");
}

#[laravel::test]
async fn a_second_admin_is_refused(app: Application) {
    make_user("first", Role::Admin).await;
    app.command("user:create --role admin --name Two --login second")
        .await
        .assert_failed()
        .assert_error_output_contains("only one is allowed");
}

#[laravel::test]
async fn an_unknown_role_is_refused(app: Application) {
    app.command("user:create --role teacher --name X --login xyz")
        .await
        .assert_failed()
        .assert_error_output_contains("`student` or `admin`");
}

#[laravel::test]
async fn a_login_name_with_an_at_sign_or_spaces_is_refused(app: Application) {
    for login in ["a@b.c", "has space", "ab"] {
        app.command_args(["user:create", "--role", "student", "--name", "X", "--login", login])
            .await
            .assert_failed()
            .assert_error_output_contains("--login");
    }
}

#[laravel::test]
async fn mismatched_passwords_create_nothing(app: Application) {
    app.command("user:create --role student --name Kana --login kana")
        .expects_password("Password", PASSWORD)
        .expects_password("Password again", "something else entirely")
        .await
        .assert_failed()
        .assert_error_output_contains("do not match");
    assert!(User::query().first().await.unwrap().is_none());
}

#[laravel::test]
async fn the_password_is_not_a_command_argument(app: Application) {
    // There is no --password option: passing one is an error and nothing is created.
    app.command("user:create --role student --name Kana --login kana --password hunter2hunter2")
        .await
        .assert_failed();
    assert!(User::query().first().await.unwrap().is_none());
}
