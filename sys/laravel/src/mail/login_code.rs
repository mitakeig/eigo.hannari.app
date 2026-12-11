use laravel::mail::Mailable;
use serde::Serialize;

use super::SUPPORT_ADDRESS;

/// The sign-in code email. No link (so it cannot be confused with phishing) and no study data.
#[derive(Mailable, Serialize)]
#[mail(subject = "eigo sign-in code", view = "mail.login-code")]
pub struct LoginCode {
    pub code: String,
    pub minutes: u32,
    #[mail(reply_to)]
    pub support: String,
}

impl LoginCode {
    pub fn new(code: String, minutes: u32) -> Self {
        Self {
            code,
            minutes,
            support: SUPPORT_ADDRESS.to_string(),
        }
    }
}
