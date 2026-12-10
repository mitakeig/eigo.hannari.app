//! Step 05: sign-in, sign-out, throttling, closed registration, response headers, policies.

mod common;

use app::models::{Attempt, AttemptMode, Question, QuestionStatus, Role, Topic};
use app::policies::AttemptPolicy;
use common::{PASSWORD, admin, make_user, student};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

fn credentials<'a>(login: &'a str, password: &'a str) -> [(&'a str, &'a str); 2] {
    [("login_name", login), ("password", password)]
}

#[laravel::test]
async fn a_guest_opening_home_is_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_page_shows_for_guests(app: Application) {
    app.get("/login").await.assert_ok();
}

#[laravel::test]
async fn a_signed_in_user_is_sent_away_from_the_login_page(app: Application) {
    let user = student().await;
    app.get("/login").acting_as(&user).await.assert_redirect_to("/");
}

#[laravel::test]
async fn signing_in_with_the_right_password_works(app: Application) {
    let user = student().await;
    let response = app.post("/login").form(credentials("student1", PASSWORD)).await;
    response.assert_redirect_to("/").assert_authenticated_as(&user);
    app.get("/").with_cookies_from(&response).await.assert_ok();
}

#[laravel::test]
async fn the_login_name_is_not_case_sensitive(app: Application) {
    let user = student().await;
    app.post("/login")
        .form(credentials("  STUDENT1", PASSWORD))
        .await
        .assert_authenticated_as(&user);
}

#[laravel::test]
async fn a_wrong_password_is_refused_without_saying_which_part_was_wrong(app: Application) {
    student().await;
    let wrong_password = app
        .post("/login")
        .form(credentials("student1", "not the password"))
        .await;
    wrong_password.assert_guest();
    let unknown_user = app.post("/login").form(credentials("nobody", PASSWORD)).await;
    unknown_user.assert_guest();
    // Same answer for both: the page does not reveal which login names exist.
    assert_eq!(wrong_password.status(), unknown_user.status());
}

#[laravel::test]
async fn the_sixth_failed_attempt_in_a_minute_is_throttled(app: Application) {
    student().await;
    for _ in 0..5 {
        app.post("/login")
            .form(credentials("student1", "wrong"))
            .await
            .assert_guest();
    }
    // Even the right password is refused while throttled.
    app.post("/login")
        .form(credentials("student1", PASSWORD))
        .await
        .assert_status(429)
        .assert_guest();
}

#[laravel::test]
async fn a_successful_sign_in_resets_the_failure_count(app: Application) {
    student().await;
    for _ in 0..4 {
        app.post("/login").form(credentials("student1", "wrong")).await;
    }
    app.post("/login")
        .form(credentials("student1", PASSWORD))
        .await
        .assert_redirect_to("/");
    for _ in 0..4 {
        app.post("/login")
            .form(credentials("student1", "wrong"))
            .await
            .assert_guest();
    }
    app.post("/login")
        .form(credentials("student1", PASSWORD))
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn throttling_is_per_login_name(app: Application) {
    student().await;
    make_user("other", Role::Admin).await;
    for _ in 0..5 {
        app.post("/login").form(credentials("student1", "wrong")).await;
    }
    app.post("/login")
        .form(credentials("other", PASSWORD))
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn signing_out_ends_the_session(app: Application) {
    let user = student().await;
    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn there_is_no_registration_verification_reset_or_social_login(app: Application) {
    let user = student().await;
    for uri in [
        "/register",
        "/forgot-password",
        "/reset-password",
        "/reset-password/token",
        "/email/verify",
        "/verify-email",
        "/auth/google",
        "/auth/google/callback",
        "/user/confirm-password",
    ] {
        app.get(uri).await.assert_not_found();
        app.get(uri).acting_as(&user).await.assert_not_found();
        assert!(
            !app.post(uri).await.status().is_success(),
            "POST {uri} must not succeed"
        );
    }
}

#[laravel::test]
async fn responses_are_private_and_not_indexable(app: Application) {
    let user = student().await;
    // `/up` (health check) holds no personal data and is outside the app middleware.
    for response in [
        app.get("/login").await,
        app.get("/").acting_as(&user).await,
        app.get("/nope").await,
    ] {
        response.assert_header("cache-control", "no-store");
        response.assert_header_contains("x-robots-tag", "noindex");
    }
}

#[laravel::test]
async fn the_session_cookie_is_http_only_and_same_site_lax(app: Application) {
    let response = app.get("/login").await;
    let cookies: Vec<String> = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().to_lowercase())
        .collect();
    // The session cookie is the one that is not the (script-readable) CSRF token.
    let session = cookies
        .iter()
        .find(|c| !c.starts_with("xsrf-token="))
        .expect("a session cookie");
    assert!(session.contains("httponly"), "{session}");
    assert!(session.contains("samesite=lax"), "{session}");
}

#[laravel::test]
async fn unknown_api_paths_need_no_login_and_reveal_nothing(app: Application) {
    app.get("/api/version").await.assert_not_found();
    app.get("/api/anything").await.assert_not_found();
}

// ---- policies: a student's rows belong to her only ----

async fn an_attempt_of(user_id: u64) -> Attempt {
    let topic = create!(Topic {
        name: format!("t{user_id}")
    })
    .await
    .unwrap();
    let question = create!(Question {
        topic_id: topic.id,
        level: "Eiken Pre-2",
        stem: "x ____",
        options: laravel::db::Json(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
        answer_index: 0i16,
        explanation: "e",
        status: QuestionStatus::Approved,
    })
    .await
    .unwrap();
    create!(Attempt {
        user_id,
        question_id: question.id,
        chosen_index: 0i16,
        is_correct: true,
        mode: AttemptMode::Round,
        answered_at: laravel::now().timestamp(),
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn a_user_may_view_her_own_attempt_and_nobody_elses(_app: Application) {
    let me = student().await;
    let other = make_user("other", Role::Student).await;
    let mine = an_attempt_of(me.id).await;
    let theirs = an_attempt_of(other.id).await;

    assert!(me.can(AttemptPolicy::view, &mine).await.unwrap());
    assert!(!me.can(AttemptPolicy::view, &theirs).await.unwrap());
}

#[laravel::test]
async fn the_admin_has_no_access_to_a_students_answer_history(_app: Application) {
    let me = student().await;
    let boss = admin().await;
    let mine = an_attempt_of(me.id).await;
    assert!(!boss.can(AttemptPolicy::view, &mine).await.unwrap());
}

#[laravel::test]
async fn a_denied_policy_check_answers_404_not_403(_app: Application) {
    let me = student().await;
    let other = make_user("other", Role::Student).await;
    let theirs = an_attempt_of(other.id).await;
    let error = me.authorize(AttemptPolicy::view, &theirs).await.unwrap_err();
    assert_eq!(error.status().as_u16(), 404);
}
