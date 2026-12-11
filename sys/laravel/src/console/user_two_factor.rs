use laravel::console::{Console, command};
use laravel::model::update;

use super::user_create::valid_email;
use crate::actions::two_factor::{self, Issued};
use crate::models::User;

/// Finds the account by sign-in name.
async fn find(login: &str) -> laravel::Result<Option<User>> {
    User::query()
        .filter(User::login_name.eq(login.trim().to_lowercase().as_str()))
        .first()
        .await
}

/// Sets the address that receives the sign-in code. The address is typed here, never passed as an
/// argument, so it stays out of the shell history and process list. A test code is emailed first;
/// the address is saved only when the code comes back right.
#[command("user:set-email")]
pub async fn user_set_email(
    /// Sign-in name of the account.
    #[arg(long)]
    login: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = find(&login).await? else {
        console.error("No account with that login name.");
        return Ok(1);
    };

    let address = console.ask("Email address for sign-in codes").required(true).await?;
    let address = address.trim().to_string();
    if !valid_email(&address) {
        console.error("That does not look like an email address. Nothing was changed.");
        return Ok(1);
    }
    if User::query()
        .filter(User::email.eq(address.as_str()))
        .filter(User::id.ne(user.id))
        .exists()
        .await?
    {
        console.warn("Another account already uses this address (allowed, for example a parent's address).");
    }

    // Send a code to the new address with a throw-away copy of the user (not saved yet).
    let mut candidate = user.clone();
    candidate.email = Some(address.clone());
    match two_factor::issue(&candidate, true).await? {
        Issued::Sent => {}
        Issued::TooSoon | Issued::TooMany => {
            console.error("A code was sent a moment ago. Wait a minute (or an hour after 5 codes) and try again.");
            return Ok(1);
        }
        _ => {
            console.error("The test code could not be sent. Nothing was changed. Check the mail settings.");
            return Ok(1);
        }
    }
    let typed = console
        .ask("Enter the 6-digit code that was emailed")
        .required(true)
        .await?;
    if !matches!(two_factor::verify(user.id, &typed).await?, two_factor::Checked::Correct) {
        console.error("The code was not right. Nothing was changed.");
        return Ok(1);
    }

    let mut user = user;
    update!(user { email: Some(address) }).await?;
    console.success(format!("Saved the address for `{}`.", user.login_name));
    Ok(0)
}

/// Turns email codes on or off for an account. Turning on needs an address (`user:set-email`).
/// This is also the recovery path: when someone cannot get codes, `--disable`, fix the address,
/// then `--enable`.
#[command("user:two-factor")]
pub async fn user_two_factor(
    /// Sign-in name of the account.
    #[arg(long)]
    login: String,
    /// Require an emailed code to sign in.
    #[arg(long)]
    enable: bool,
    /// Go back to password-only sign-in.
    #[arg(long)]
    disable: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if enable == disable {
        console.error("Give exactly one of --enable or --disable.");
        return Ok(1);
    }
    let Some(mut user) = find(&login).await? else {
        console.error("No account with that login name.");
        return Ok(1);
    };
    if enable && user.email.as_deref().is_none_or(str::is_empty) {
        console.error("This account has no email address yet. Run user:set-email first.");
        return Ok(1);
    }
    update!(user {
        two_factor_enabled: enable
    })
    .await?;
    console.success(format!(
        "Email codes are now {} for `{}`.",
        if enable { "ON" } else { "OFF" },
        user.login_name
    ));
    Ok(0)
}
