use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{Role, User};

const MIN_PASSWORD_LENGTH: usize = 12;

/// Validates a sign-in name: 3–50 characters of a–z, 0–9, `-` and `_`.
fn valid_login_name(login: &str) -> bool {
    (3..=50).contains(&login.len())
        && login
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Create the student or the admin account (there is one of each; nobody can register).
/// The password is asked for interactively, never passed as an argument, so it stays out of the
/// shell history and process list.
#[command("user:create")]
pub async fn user_create(
    /// `student` or `admin`.
    #[arg(long)]
    role: String,
    /// Display name (for the greeting).
    #[arg(long)]
    name: String,
    /// Sign-in name: a–z, 0–9, `-`, `_` (3–50 characters). Not an email address.
    #[arg(long)]
    login: String,
    /// Optional: where the sign-in code is sent. Asked for interactively when 2FA is set up
    /// with `user:set-email`; pass `--email` only to set it at creation.
    #[arg(long)]
    email: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let role = match role.as_str() {
        "student" => Role::Student,
        "admin" => Role::Admin,
        _ => {
            console.error("--role must be `student` or `admin`.");
            return Ok(1);
        }
    };
    let login = login.trim().to_lowercase();
    if !valid_login_name(&login) {
        console.error("--login must be 3-50 characters of a-z, 0-9, `-` or `_`.");
        return Ok(1);
    }
    let name = name.trim().to_string();
    if name.is_empty() {
        console.error("--name must not be empty.");
        return Ok(1);
    }

    // One student and one admin at most.
    if User::query().filter(User::role.eq(role)).exists().await? {
        console.error(format!(
            "A {} account already exists; only one is allowed.",
            role_name(role)
        ));
        return Ok(1);
    }
    if User::query()
        .filter(User::login_name.eq(login.as_str()))
        .exists()
        .await?
    {
        console.error("That login name is already taken.");
        return Ok(1);
    }

    let email = match email.as_deref().map(str::trim).filter(|e| !e.is_empty()) {
        Some(address) if valid_email(address) => Some(address.to_string()),
        Some(_) => {
            console.error("--email does not look like an email address.");
            return Ok(1);
        }
        None => None,
    };

    let password = console
        .password("Password")
        .required(true)
        .validate(|p: &String| {
            if p.chars().count() >= MIN_PASSWORD_LENGTH {
                Ok(())
            } else {
                Err("Use at least 12 characters.")
            }
        })
        .await?;
    let again = console.password("Password again").required(true).await?;
    if password != again {
        console.error("The passwords do not match. Nothing was created.");
        return Ok(1);
    }

    create!(User {
        name: &name,
        login_name: &login,
        role,
        email,
        password: &password
    })
    .await?;
    console.success(format!("Created the {} account `{login}`.", role_name(role)));
    Ok(0)
}

/// A deliberately simple shape check: one `@`, something on each side, a dot in the domain.
pub(super) fn valid_email(address: &str) -> bool {
    let Some((local, domain)) = address.split_once('@') else {
        return false;
    };
    address.len() <= 254
        && !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !address.chars().any(char::is_whitespace)
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Student => "student",
        Role::Admin => "admin",
    }
}
