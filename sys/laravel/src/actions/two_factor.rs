//! Email sign-in codes (Step 16): issue, resend and verify.
//!
//! Rules: 6 digits from the OS random generator; only an HMAC (keyed with `APP_KEY`) is stored;
//! valid 10 minutes, once, 5 wrong tries; one open code per user (a new one voids the old one);
//! resend at most every 60 seconds and 5 per hour. Nothing here logs a code or an address.

use hmac::{Hmac, KeyInit, Mac};
use laravel::db::{self, col, values};
use laravel::model::{create, update};
use laravel::prelude::Dates;
use laravel::time::{Timestamp, ToSpan};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use crate::mail::{self, LoginCode};
use crate::models::{LoginChallenge, User};

pub const CODE_MINUTES: i64 = 10;
pub const MAX_WRONG_TRIES: i16 = 5;
pub const RESEND_GAP_SECONDS: i64 = 60;
pub const MAX_CODES_PER_HOUR: u64 = 5;

/// What happened when a code was requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issued {
    /// A new code was emailed.
    Sent,
    /// A code sent less than a minute ago is still usable; nothing new was sent (sign-in only).
    Reused,
    /// Asked again within 60 seconds.
    TooSoon,
    /// 5 codes in the last hour.
    TooMany,
    /// The account has no address.
    NoAddress,
    /// The mailer failed or timed out. The code was voided.
    Failed,
}

/// What happened when a code was checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checked {
    Correct,
    /// Wrong; this many tries are left.
    Wrong(i16),
    /// The code is used up (5 wrong tries), expired, already used, or never sent: ask for a new one.
    Void,
}

fn now() -> Timestamp {
    laravel::now().timestamp()
}

/// A 6-digit code, uniform over 000000–999999 (rejection sampling, no modulo bias).
pub fn generate_code() -> laravel::Result<String> {
    const LIMIT: u32 = 4_294_000_000; // the largest multiple of 1,000,000 that fits in a u32
    loop {
        let mut bytes = [0u8; 4];
        getrandom::fill(&mut bytes).map_err(|e| laravel::Error::msg(format!("no random bytes: {e}")))?;
        let n = u32::from_le_bytes(bytes);
        if n < LIMIT {
            return Ok(format!("{:06}", n % 1_000_000));
        }
    }
}

/// The stored form of a code: HMAC-SHA256 keyed with `APP_KEY`, bound to the user, in hex.
pub fn hash_code(user_id: u64, code: &str) -> laravel::Result<String> {
    let key = laravel::config()
        .app
        .key
        .clone()
        .ok_or_else(|| laravel::Error::msg("APP_KEY is not set"))?;
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(format!("eigo-login-code-v1|{key}").as_bytes())
        .map_err(|e| laravel::Error::msg(format!("bad HMAC key: {e}")))?;
    mac.update(format!("{user_id}|{code}").as_bytes());
    Ok(mac.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect())
}

/// `k***@gmail.com`: enough for the owner to recognise the address, not to learn it.
pub fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) => {
            let first: String = local.chars().take(1).collect();
            format!("{first}***@{domain}")
        }
        None => "***".to_string(),
    }
}

fn is_open(challenge: &LoginChallenge, at: Timestamp) -> bool {
    challenge.consumed_at.is_none() && challenge.expires_at > at && challenge.attempts < MAX_WRONG_TRIES
}

async fn void_open_codes(user_id: u64) -> laravel::Result<()> {
    db::table("login_challenges")
        .filter(col("user_id").eq(user_id) & col("consumed_at").is_null())
        .update(values! { consumed_at: now() })
        .await?;
    Ok(())
}

/// Emails a new code. `resend` is true for the "send again" button (never reuses the old code).
pub async fn issue(user: &User, resend: bool) -> laravel::Result<Issued> {
    let Some(address) = user.email.as_deref().filter(|a| !a.is_empty()) else {
        return Ok(Issued::NoAddress);
    };
    let at = now();

    let latest = LoginChallenge::query()
        .filter(LoginChallenge::user_id.eq(user.id))
        .order_by(LoginChallenge::id.desc())
        .first()
        .await?;
    if let Some(latest) = &latest
        && latest.created_at > at.minus(RESEND_GAP_SECONDS.seconds())
    {
        return Ok(if !resend && is_open(latest, at) {
            Issued::Reused
        } else {
            Issued::TooSoon
        });
    }

    let last_hour = LoginChallenge::query()
        .filter(LoginChallenge::user_id.eq(user.id))
        .filter(LoginChallenge::created_at.gt(at.minus(1.hours())))
        .count()
        .await?;
    if last_hour >= MAX_CODES_PER_HOUR {
        return Ok(Issued::TooMany);
    }

    void_open_codes(user.id).await?;
    let code = generate_code()?;
    let challenge = create!(LoginChallenge {
        user_id: user.id,
        code_hash: hash_code(user.id, &code)?,
        expires_at: at.plus(CODE_MINUTES.minutes()),
    })
    .await?;

    if mail::deliver(address, LoginCode::new(code, CODE_MINUTES as u32)).await {
        tracing::info!(user_id = user.id, "sign-in code sent");
        Ok(Issued::Sent)
    } else {
        let mut challenge = challenge;
        update!(challenge {
            consumed_at: Some(now())
        })
        .await?;
        tracing::warn!(user_id = user.id, "sign-in code could not be sent");
        Ok(Issued::Failed)
    }
}

/// Checks a typed code against the user's open code. A right code is used up at once.
pub async fn verify(user_id: u64, typed: &str) -> laravel::Result<Checked> {
    let at = now();
    let Some(mut challenge) = LoginChallenge::query()
        .filter(LoginChallenge::user_id.eq(user_id))
        .filter(LoginChallenge::consumed_at.is_null())
        .order_by(LoginChallenge::id.desc())
        .first()
        .await?
    else {
        return Ok(Checked::Void);
    };
    if !is_open(&challenge, at) {
        return Ok(Checked::Void);
    }

    let typed: String = typed.chars().filter(|c| !c.is_whitespace()).collect();
    let expected = hash_code(user_id, &typed)?;
    let matches = bool::from(expected.as_bytes().ct_eq(challenge.code_hash.as_bytes()));

    if matches && typed.len() == 6 {
        update!(challenge { consumed_at: Some(at) }).await?;
        return Ok(Checked::Correct);
    }

    let attempts = challenge.attempts + 1;
    if attempts >= MAX_WRONG_TRIES {
        update!(challenge {
            attempts,
            consumed_at: Some(at)
        })
        .await?;
        return Ok(Checked::Void);
    }
    update!(challenge { attempts }).await?;
    Ok(Checked::Wrong(MAX_WRONG_TRIES - attempts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_all_but_the_first_letter() {
        assert_eq!(mask_email("alice@example.test"), "a***@example.test");
        assert_eq!(mask_email("nonsense"), "***");
    }

    #[test]
    fn codes_are_six_digits() {
        for _ in 0..200 {
            let code = generate_code().unwrap();
            assert_eq!(code.len(), 6);
            assert!(code.chars().all(|c| c.is_ascii_digit()));
        }
    }
}
