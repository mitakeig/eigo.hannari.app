//! Step 16: email sign-in codes (2FA).

mod common;

use app::actions::two_factor::{self, Checked, Issued};
use app::mail::LoginCode;
use app::models::{LoginChallenge, Role};
use common::{EMAIL, PASSWORD, user_with_2fa};
use laravel::db::{self, values};
use laravel::mail;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn credentials<'a>(login: &'a str, password: &'a str) -> [(&'a str, &'a str); 2] {
    [("login_name", login), ("password", password)]
}

fn app_requiring_2fa() -> Application {
    app::testing::configure().with_env("REQUIRE_2FA", "true").create()
}

/// Signs in with the password and returns the pending response plus the code that was emailed.
async fn password_step(app: &Application, fake: &mail::MailFake) -> (TestResponse, String) {
    let response = app.post("/login").form(credentials("student1", PASSWORD)).await;
    let code = fake
        .sent::<LoginCode>()
        .last()
        .expect("a code was emailed")
        .mailable()
        .code
        .clone();
    (response, code)
}

/// Makes the newest code old enough that a new one may be requested (the 60-second gap).
async fn age_codes(minutes: i64) {
    let ago = laravel::now().timestamp().minus(minutes.minutes());
    db::table("login_challenges")
        .update(values! { created_at: ago })
        .await
        .unwrap();
}

#[laravel::test]
async fn a_right_password_emails_a_code_and_leaves_the_visitor_a_guest(app: Application) {
    user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (response, code) = password_step(&app, &fake).await;

    response.assert_redirect_to("/login/verify").assert_guest();
    assert_eq!(code.len(), 6);
    fake.assert_sent_times::<LoginCode>(1);
    fake.assert_sent_where::<LoginCode>(|sent| {
        sent.has_to(EMAIL)
            && sent.subject() == "eigo sign-in code"
            && sent.text().is_some_and(|t| t.contains(&code))
            && !sent.html().unwrap_or_default().contains("http")
            && !sent.html().unwrap_or_default().contains("<a ")
    });
}

#[laravel::test]
async fn while_the_code_is_pending_no_protected_page_opens(app: Application) {
    user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (response, _) = password_step(&app, &fake).await;

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");
    app.get("/api/today")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");
    app.get("/tower")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");
    app.get("/login/verify").with_cookies_from(&response).await.assert_ok();
}

#[laravel::test]
async fn the_right_code_signs_in_once(app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (pending, code) = password_step(&app, &fake).await;

    let done = app
        .post("/login/verify")
        .with_cookies_from(&pending)
        .form([("code", code.as_str())])
        .await;
    done.assert_redirect_to("/").assert_authenticated_as(&user);
    app.get("/").with_cookies_from(&done).await.assert_ok();

    // The same code never works again.
    assert_eq!(two_factor::verify(user.id, &code).await.unwrap(), Checked::Void);
}

#[laravel::test]
async fn the_stored_code_is_a_keyed_hash_not_the_code(app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (_, code) = password_step(&app, &fake).await;

    let rows = LoginChallenge::query().get().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_ne!(rows[0].code_hash, code);
    assert_eq!(rows[0].code_hash.len(), 64);
    assert_eq!(rows[0].code_hash, two_factor::hash_code(user.id, &code).unwrap());
}

#[laravel::test]
async fn five_wrong_codes_void_the_code_even_for_the_right_one(app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (_, code) = password_step(&app, &fake).await;
    let wrong = if code == "000000" { "111111" } else { "000000" };

    for tries_left in (1..=4).rev() {
        assert_eq!(
            two_factor::verify(user.id, wrong).await.unwrap(),
            Checked::Wrong(tries_left)
        );
    }
    assert_eq!(two_factor::verify(user.id, wrong).await.unwrap(), Checked::Void);
    assert_eq!(two_factor::verify(user.id, &code).await.unwrap(), Checked::Void);
}

#[laravel::test]
async fn an_expired_code_is_refused(app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (_, code) = password_step(&app, &fake).await;

    let past = laravel::now().timestamp().minus(1.minutes());
    db::table("login_challenges")
        .update(values! { expires_at: past })
        .await
        .unwrap();
    assert_eq!(two_factor::verify(user.id, &code).await.unwrap(), Checked::Void);
}

#[laravel::test]
async fn a_wrong_code_on_the_page_is_an_error_not_a_sign_in(app: Application) {
    user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (pending, code) = password_step(&app, &fake).await;
    let wrong = if code == "000000" { "111111" } else { "000000" };

    app.post("/login/verify")
        .with_cookies_from(&pending)
        .form([("code", wrong)])
        .await
        .assert_invalid(&["code"])
        .assert_guest();
}

#[laravel::test]
async fn a_wrong_password_sends_no_email(app: Application) {
    user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();

    app.post("/login")
        .form(credentials("student1", "not the password"))
        .await
        .assert_guest();
    app.post("/login")
        .form(credentials("nobody", PASSWORD))
        .await
        .assert_guest();
    fake.assert_nothing_sent();
}

#[laravel::test]
async fn the_code_page_needs_a_pending_sign_in(app: Application) {
    user_with_2fa("student1", Role::Student).await;
    app.get("/login/verify").await.assert_redirect_to("/login");
    app.post("/login/verify")
        .form([("code", "123456")])
        .await
        .assert_redirect_to("/login");
    app.post("/login/verify/resend").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_code_page_hides_most_of_the_address(app: Application) {
    user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (pending, _) = password_step(&app, &fake).await;

    app.get("/login/verify")
        .with_cookies_from(&pending)
        .await
        .assert_see("a***@example.test")
        .assert_dont_see(EMAIL);
}

#[laravel::test]
async fn a_new_code_cannot_be_asked_for_within_a_minute_and_voids_the_old_one_after(app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (pending, first) = password_step(&app, &fake).await;

    // Right away: refused, nothing more is sent.
    app.post("/login/verify/resend")
        .with_cookies_from(&pending)
        .await
        .assert_invalid(&["code"]);
    fake.assert_sent_times::<LoginCode>(1);

    // Signing in again within the minute reuses the code instead of sending another.
    app.post("/login").form(credentials("student1", PASSWORD)).await;
    fake.assert_sent_times::<LoginCode>(1);

    // After a minute, a new code is sent and the old one stops working.
    age_codes(2).await;
    app.post("/login/verify/resend")
        .with_cookies_from(&pending)
        .await
        .assert_redirect_to("/login/verify");
    fake.assert_sent_times::<LoginCode>(2);
    let second = fake.sent::<LoginCode>().last().unwrap().mailable().code.clone();
    if first != second {
        assert_eq!(two_factor::verify(user.id, &first).await.unwrap(), Checked::Wrong(4));
    }
    assert_eq!(two_factor::verify(user.id, &second).await.unwrap(), Checked::Correct);
}

#[laravel::test]
async fn five_codes_in_an_hour_is_the_limit(_app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();

    for _ in 0..5 {
        assert_eq!(two_factor::issue(&user, true).await.unwrap(), Issued::Sent);
        age_codes(2).await;
    }
    assert_eq!(two_factor::issue(&user, true).await.unwrap(), Issued::TooMany);
    fake.assert_sent_times::<LoginCode>(5);
}

#[laravel::test]
async fn an_account_without_an_address_gets_no_code(_app: Application) {
    let mut user = user_with_2fa("student1", Role::Student).await;
    user.email = None;
    let fake = mail::fake();
    assert_eq!(two_factor::issue(&user, false).await.unwrap(), Issued::NoAddress);
    fake.assert_nothing_sent();
}

#[laravel::test]
async fn an_account_without_2fa_signs_in_as_before(app: Application) {
    let user = common::student().await;
    let fake = mail::fake();
    app.post("/login")
        .form(credentials("student1", PASSWORD))
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);
    fake.assert_nothing_sent();
}

#[laravel::test(app = app_requiring_2fa)]
async fn with_require_2fa_an_account_without_2fa_cannot_sign_in(app: Application) {
    common::student().await;
    app.post("/login")
        .form(credentials("student1", PASSWORD))
        .await
        .assert_invalid(&["login_name"])
        .assert_guest();
}

#[laravel::test(app = app_requiring_2fa)]
async fn with_require_2fa_an_account_with_2fa_still_signs_in(app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let fake = mail::fake();
    let (pending, code) = password_step(&app, &fake).await;
    app.post("/login/verify")
        .with_cookies_from(&pending)
        .form([("code", code.as_str())])
        .await
        .assert_authenticated_as(&user);
}

#[laravel::test]
async fn the_user_json_never_carries_the_address(_app: Application) {
    let user = user_with_2fa("student1", Role::Student).await;
    let json = serde_json::to_string(&user).unwrap();
    assert!(!json.contains("example.test"), "{json}");
}

#[laravel::test]
async fn two_accounts_may_share_one_address(_app: Application) {
    // The framework's first migration made `users.email` UNIQUE; Step 16 drops it so the student
    // can use a parent's address.
    user_with_2fa("student1", Role::Student).await;
    user_with_2fa("admin1", Role::Admin).await;
}
