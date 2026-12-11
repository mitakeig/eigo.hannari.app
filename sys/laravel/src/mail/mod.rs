//! Outgoing email (Step 16). The sending layer is not specific to sign-in codes: Step 14
//! (reminders) sends its own mailables through [`deliver`].
//!
//! Privacy: nothing here logs an address, a subject or a body. Only "sent" or "failed" is logged.

mod login_code;

use std::time::Duration;

use laravel::mail::{self, Mailable};

pub use login_code::LoginCode;

/// The human mailbox that replies go to (`Reply-To`). Receiving is set up outside the app.
pub const SUPPORT_ADDRESS: &str = "support@hannari.app";

/// How long one delivery may take. A slow provider must not hold a sign-in request open.
const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// Sends one email now (inside the request), with a timeout. Returns whether it was handed to the
/// mailer. The error is logged without the address or content.
pub async fn deliver(to: &str, mailable: impl Mailable) -> bool {
    match tokio::time::timeout(SEND_TIMEOUT, mail::to(to).send(mailable)).await {
        Ok(Ok(_)) => true,
        Ok(Err(error)) => {
            tracing::warn!(error = %error, "email was not sent");
            false
        }
        Err(_) => {
            tracing::warn!("email was not sent: the mailer timed out");
            false
        }
    }
}

/// Whether this environment may use this mailer. The `log` mailer writes each email, codes
/// included, to the log, so production must not use it.
pub fn mailer_allowed(production: bool, mailer: &str) -> bool {
    !(production && mailer == "log")
}

/// Refuses to boot a production app whose mailer only writes to the log: sign-in codes would end
/// up in the logs.
pub fn check_production_mailer() -> laravel::Result<()> {
    let config = laravel::config();
    if !mailer_allowed(config.app.env.is_production(), &config.mail.default) {
        return Err(laravel::Error::msg(
            "MAIL_MAILER=log is not allowed in production: sign-in codes would be written to the log. Set MAIL_MAILER=ses.",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::mailer_allowed;

    #[test]
    fn production_refuses_the_log_mailer() {
        assert!(!mailer_allowed(true, "log"));
        assert!(mailer_allowed(true, "ses"));
        assert!(mailer_allowed(false, "log"));
    }
}
