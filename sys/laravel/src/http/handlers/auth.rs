use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use laravel::validation::invalid;

use crate::actions::two_factor::{self, Checked, Issued};
use crate::config::services::TwoFactor;
use crate::http::handlers::home;
use crate::models::User;

/// Session key holding the user id between the password step and the code step. While it is set
/// (and nothing else), the visitor is a guest: no protected route opens.
const PENDING_KEY: &str = "two_factor_user";

/// Failed sign-ins allowed per minute for one login name from one address.
const FAILED_LOGINS_PER_MINUTE: u32 = 5;

#[laravel::auth::page(login)]
pub async fn show_login(session: Session) -> Page {
    // Coming back to the password form ("start over") drops a half-finished sign-in.
    session.forget(PENDING_KEY);
    inertia::render("auth/Login", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required)]
    login_name: String,
    #[validate(required)]
    password: Password,
}

/// Signs in. Only failed attempts count toward the limit; a success clears the counter.
/// The password is never logged (`Password` keeps it out of logs).
///
/// With 2FA on, a right password only starts the code step: the visitor stays a guest until the
/// emailed code is entered. A wrong password never sends an email.
pub async fn login(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(FAILED_LOGINS_PER_MINUTE);
    let key = format!("login:{}|{}", login.login_name, login.request().ip());

    rate_limit::check(&key, limit).await??;

    session.forget(PENDING_KEY);
    let Some(user) = auth.validate(&login.login_name, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(login_name => "These credentials do not match our records.");
    };

    if !user.two_factor_enabled {
        if laravel::config().section::<TwoFactor>().required {
            invalid!(login_name => "Email sign-in is not set up for this account yet. Please ask the administrator.");
        }
        rate_limit::clear(&key).await?;
        auth.login(&user).await?;
        return Ok(Redirect::intended(home::show, ()));
    }

    rate_limit::clear(&key).await?;
    match two_factor::issue(&user, false).await? {
        Issued::Sent => {
            session.put(PENDING_KEY, user.id);
            Ok(Redirect::to("/login/verify").with("status", "We emailed you a 6-digit code."))
        }
        Issued::Reused => {
            session.put(PENDING_KEY, user.id);
            Ok(Redirect::to("/login/verify"))
        }
        Issued::TooSoon => {
            invalid!(login_name => "Please wait a minute, then sign in again.");
        }
        Issued::TooMany => {
            invalid!(login_name => "Too many codes were sent. Please try again in an hour.");
        }
        Issued::NoAddress => {
            invalid!(login_name => "No email address is set for this account. Please ask the administrator.");
        }
        Issued::Failed => {
            invalid!(login_name => "The code could not be sent. Please wait a little and try again. / 送れませんでした。少し待ってもう一度お試しください。");
        }
    }
}

/// The user who passed the password step, if any (and still has 2FA on).
async fn pending_user(session: &Session) -> laravel::Result<Option<User>> {
    let Some(id) = session.get::<u64>(PENDING_KEY) else {
        return Ok(None);
    };
    Ok(User::find(id).await?.filter(|user| user.two_factor_enabled))
}

pub async fn show_verify(session: Session) -> laravel::Result<Response> {
    let Some(user) = pending_user(&session).await? else {
        session.forget(PENDING_KEY);
        return Ok(Redirect::to("/login").into_response());
    };
    let masked = user.email.as_deref().map(two_factor::mask_email).unwrap_or_default();
    Ok(inertia::render("auth/Verify", props! { "email" => masked }).into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct VerifyCode {
    #[validate(required)]
    code: String,
}

pub async fn verify(auth: Auth<User>, session: Session, form: ValidRequest<VerifyCode>) -> laravel::Result<Redirect> {
    let Some(user) = pending_user(&session).await? else {
        session.forget(PENDING_KEY);
        return Ok(Redirect::to("/login"));
    };
    let limit = Limit::per_minute(FAILED_LOGINS_PER_MINUTE);
    let key = format!("verify:{}|{}", user.id, form.request().ip());
    rate_limit::check(&key, limit).await??;

    match two_factor::verify(user.id, &form.code).await? {
        Checked::Correct => {
            rate_limit::clear(&key).await?;
            session.forget(PENDING_KEY);
            auth.login(&user).await?;
            Ok(Redirect::intended(home::show, ()))
        }
        Checked::Wrong(left) => {
            rate_limit::hit(&key, limit).await?;
            invalid!(code => format!("That code is not right. {left} tries left."));
        }
        Checked::Void => {
            rate_limit::hit(&key, limit).await?;
            invalid!(code => "That code has expired or was used up. Press “Send a new code”.");
        }
    }
}

pub async fn resend(session: Session) -> laravel::Result<Redirect> {
    let Some(user) = pending_user(&session).await? else {
        session.forget(PENDING_KEY);
        return Ok(Redirect::to("/login"));
    };
    match two_factor::issue(&user, true).await? {
        Issued::Sent | Issued::Reused => Ok(Redirect::to("/login/verify").with("status", "We emailed you a new code.")),
        Issued::TooSoon => {
            invalid!(code => "Please wait a minute before asking for another code.");
        }
        Issued::TooMany => {
            invalid!(code => "Too many codes were sent. Please try again in an hour.");
        }
        Issued::NoAddress => {
            invalid!(code => "No email address is set for this account. Please ask the administrator.");
        }
        Issued::Failed => {
            invalid!(code => "The code could not be sent. Please wait a little and try again. / 送れませんでした。少し待ってもう一度お試しください。");
        }
    }
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}
