use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::http::handlers::home;
use crate::models::User;

/// Failed sign-ins allowed per minute for one login name from one address.
const FAILED_LOGINS_PER_MINUTE: u32 = 5;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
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
pub async fn login(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(FAILED_LOGINS_PER_MINUTE);
    let key = format!("login:{}|{}", login.login_name, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth.attempt(&login.login_name, &login.password).await {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(home::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}
