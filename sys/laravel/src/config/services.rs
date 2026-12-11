use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Step 16: whether every account must sign in with an emailed code.
#[derive(Debug, Clone, Section)]
pub struct TwoFactor {
    /// `REQUIRE_2FA=true` refuses sign-in for accounts without 2FA (set it only after both
    /// accounts have an address and 2FA on; it is `false` while rolling out).
    #[env("REQUIRE_2FA", default = false)]
    pub required: bool,
}
